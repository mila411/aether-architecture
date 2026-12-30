//! External observations. A date or a band can label an event only
//! here. The ordinary reader never decides to attach or release itself.
use crate::{Instrument, Joint, Payment, Reader, State, Tap};
use aether_harp::Result;
pub use aether_trestle::bench::{History, MARK};
use aether_trestle::scale::{Charge, Scales};

pub const MESHES: [usize; 7] = [2, 4, 8, 16, 32, 64, 128];
pub fn band(x: f64) -> i8 {
    if x >= MARK {
        1
    } else if x <= -MARK {
        -1
    } else {
        0
    }
}
pub fn rate(q: usize) -> Result<usize> {
    if !MESHES.contains(&q) {
        return Err("unknown mesh");
    }
    Ok(64 * q)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub mass: f64,
    pub spring: f64,
    /// Force in units of MARK.
    pub drag: f64,
    pub stop: f64,
    /// Half of the free travel in marks.
    pub play: f64,
}
impl Material {
    pub const fn new(mass: f64, spring: f64, drag: f64, stop: f64, play: f64) -> Self {
        Self {
            mass,
            spring,
            drag,
            stop,
            play,
        }
    }
    pub fn reader(self, tap: Tap, offset: f64) -> Reader {
        Reader {
            mass: self.mass,
            spring: self.spring,
            friction: self.drag * MARK,
            stiffness: self.stop,
            play: self.play * MARK,
            offset: offset * MARK,
            tap,
        }
    }
    pub fn free(mut self) -> Self {
        self.stop = 0.;
        self
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Fixture {
    pub material: Material,
    pub tap: Tap,
    /// Installed before the shot. Neither copy calibrates from its hand.
    pub bias: f64,
    pub lift: Charge,
    pub reverse: bool,
    pub drive: f64,
    pub stiffness: f64,
}
impl Fixture {
    pub fn fall(material: Material) -> Self {
        Self {
            material,
            tap: Tap::Hand,
            bias: 1.125,
            lift: Charge::Loaded,
            reverse: false,
            drive: 1.,
            stiffness: 1.,
        }
    }
    pub fn rise(material: Material) -> Self {
        Self {
            lift: Charge::Empty,
            bias: 0.,
            ..Self::fall(material)
        }
    }
    pub fn mount(mut self, tap: Tap) -> Self {
        self.tap = tap;
        self
    }
    pub fn build(self, q: usize) -> Result<(Joint, [State; 2])> {
        if !(0. ..=16.).contains(&self.drive) {
            return Err("invalid preparation");
        }
        let t = rate(q)?;
        let pair = Scales::new(self.lift, self.stiffness, t)?;
        let a = if self.reverse { -1. } else { 1. };
        let rest = match self.tap {
            Tap::Hand => self.bias,
            Tap::Centre => 0.,
            Tap::Ruler => -self.bias,
        };
        let hardware = Instrument {
            mount: pair.mount,
            reader: self.material.reader(self.tap, rest * a),
        };
        let twins = pair.initial.map(|s| {
            let mut z = State::split(s);
            z.y = z.y.map(|x| a * x);
            z.v = z.v.map(|x| a * x * self.drive);
            z
        });
        Ok((Joint::new(hardware, t, [0.; 2])?, twins))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Track {
    pub entries: usize,
    pub first: usize,
    pub loss: usize,
    pub again: usize,
    pub sign: i8,
    pub now: i8,
    pub low: f64,
    pub high: f64,
}
impl Track {
    pub fn see(&mut self, i: usize, x: f64) {
        let k = band(x);
        if i == 0 {
            self.low = x;
            self.high = x
        }
        // Keep the first representation on ties. In particular,
        // f64::max can choose either signed zero on different targets.
        if x < self.low {
            self.low = x
        }
        if x > self.high {
            self.high = x
        }
        if k != self.now {
            if k != 0 {
                self.entries += 1;
                if self.sign == 0 {
                    self.sign = k;
                    self.first = i
                } else if self.loss > 0 && self.sign == k && self.again == 0 {
                    self.again = i
                }
            } else if self.loss == 0 {
                self.loss = i
            }
        }
        self.now = k;
    }
    pub fn peak(self) -> f64 {
        self.low.abs().max(self.high.abs())
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    pub x: Track,
    pub d: Track,
    pub g: Track,
    pub first: usize,
    pub open: usize,
    pub next: usize,
    pub contacts: usize,
    pub low_before: f64,
    pub dry: [f64; 3],
    pub numerical: f64,
    pub tip: f64,
    pub heel: f64,
    pub slip: f64,
    pub flux: f64,
    pub impulse: f64,
    pub push: f64,
    pub to_reader: f64,
    pub to_core: f64,
    pub peak_store: f64,
    pub local: f64,
    pub force: f64,
    pub e0: f64,
    pub p0: f64,
    pub held: usize,
    pub end: State,
    pub residual: [f64; 2],
    touching: bool,
}
impl Watch {
    pub fn start(m: Instrument, s: State) -> Self {
        let mut w = Self {
            e0: m.energy(&s),
            p0: m.momentum(&s),
            low_before: s.y[0],
            end: s,
            ..Self::default()
        };
        w.x.see(0, s.y[0]);
        w.g.see(0, s.gap());
        w.d.see(0, s.y[2]);
        w
    }
    pub fn add(&mut self, i: usize, m: Instrument, s: State, bill: Payment) {
        self.x.see(i, s.y[0]);
        self.d.see(i, s.y[2]);
        self.g.see(i, s.gap());
        if self.x.again == 0 && s.y[0] < self.low_before {
            self.low_before = s.y[0]
        }
        if bill.touch != 0. && !self.touching {
            self.contacts += 1;
            if self.first == 0 {
                self.first = i
            } else if self.next == 0 {
                self.next = i
            }
        }
        self.touching = m.reader.compression(&s) != 0. && m.reader.stiffness > 0.;
        if self.first != 0 && self.open == 0 && !self.touching {
            self.open = i
        }
        for (v, l) in self.dry.iter_mut().zip(bill.dry) {
            *v += l
        }
        self.numerical += bill.numerical;
        self.tip += bill.tip;
        self.heel += bill.heel;
        self.slip += bill.slip;
        self.flux += bill.flux;
        self.impulse += bill.impulse;
        self.push += bill.touch.abs();
        let back = bill.tip + bill.heel;
        self.to_reader += (-back).max(0.);
        self.to_core += back.max(0.);
        self.peak_store = self.peak_store.max(m.store(&s));
        self.local = self.local.max(bill.error.abs()).max(bill.core_error.abs());
        self.force = self.force.max(bill.force_error);
        self.end = s;
    }
    pub fn finish(&mut self, m: Instrument) -> Result<()> {
        let de = m.energy(&self.end) - self.e0
            + self.dry.iter().sum::<f64>()
            + self.numerical
            + self.slip
            - self.flux;
        let dp = m.momentum(&self.end) - self.p0 - self.impulse;
        self.residual = [de, dp];
        if !(de.abs() < 1e-12 && dp.abs() < 1e-11) {
            return Err("detector balance");
        }
        Ok(())
    }
}
/// A copy may leave the jaws open after an unloaded step. The
/// ordinary setting (zero) never releases. Stop only at verified rest.
pub fn isolated(
    mut j: Joint,
    mut s: State,
    steps: usize,
    detach: usize,
    mut see: impl FnMut(usize, State, Payment),
) -> Result<Watch> {
    let mut info = Watch::start(j.instrument(), s);
    see(0, s, Payment::default());
    for i in 1..=steps {
        let flow = j.advance(&mut s, [0.; 2])?;
        let m = j.instrument();
        info.add(i, m, s, flow);
        see(i, s, flow);
        if i == detach {
            j.open(&s)?
        }
        if j.instrument().holds(&s) {
            info.held = i;
            break;
        }
    }
    info.finish(j.instrument())?;
    Ok(info)
}
