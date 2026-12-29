#![forbid(unsafe_code)]
//! Harp. A finite, deformable recipient and a launch port in the medium.
//! The four optical and elastic kernels are exactly Coil's. Share source
//! so the previous construction remains a runnable, unmodified control.
#[path = "../../aether-coil/src/corner.rs"]
mod corner;
pub mod lab;
#[path = "../../aether-coil/src/math.rs"]
pub mod math;
#[path = "../../aether-coil/src/pipe.rs"]
mod pipe;
pub mod receiver;
pub mod rig;
#[path = "../../aether-coil/src/skin.rs"]
pub mod skin;
use corner::Corner;
pub use math::{Sum, Vector};
use pipe::{Arm, Plane, Span};
pub use receiver::{Exchange, Instrument, Pair, Spring};
use skin::{Face, Skin};
use std::f64::consts::PI;
pub type Result<T> = std::result::Result<T, &'static str>;
pub const C: f64 = 8.;
pub const SOURCE_MASS: f64 = 8.;

/// The port stays at a material cross-section of arm A. Initial emission
/// sets the carriage momentum. A returning share is absorbed, with its
/// excess energy spinning two balanced rotors (unit inertia each).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lamp {
    pub axial: f64,
    pub spin: f64,
}
impl Lamp {
    pub fn energy(self) -> f64 {
        self.axial * self.axial / (2. * SOURCE_MASS) + self.spin * self.spin
    }
    fn take(&mut self, e: f64) -> Result<()> {
        if e == 0. {
            return Ok(());
        }
        let dp = e / C;
        let heat = e - dp * (self.axial + 0.5 * dp) / SOURCE_MASS;
        if !(heat > 0. && heat.is_finite()) {
            return Err("impossible return");
        }
        self.axial += dp;
        self.spin = (self.spin * self.spin + heat).sqrt();
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub n: usize,
    pub arms: [f64; 2],
    pub dose: f64,
    pub mass: f64,
    /// Clear half-width and soft edge of either axial entrance.
    pub gap: Option<(f64, f64)>,
    pub tap: f64,
    /// Spatial energy imbalance, mirrored sampling when Some.
    pub bias: Option<f64>,
    pub load: Instrument,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            n: 64,
            arms: [10.; 2],
            dose: 0.25,
            mass: 16.,
            gap: Some((0.012, 0.002)),
            tap: 0.,
            bias: None,
            load: Instrument::default(),
        }
    }
}
impl Setup {
    pub fn price(self) -> f64 {
        self.dose + (self.dose / C).powi(2) / (2. * SOURCE_MASS)
    }
    fn check(self) -> Result<[usize; 2]> {
        if !(8..=512).contains(&self.n)
            || self.n % 8 != 0
            || !(1e-6..=1.).contains(&self.dose)
            || !(0.125..=1e6).contains(&self.mass)
            || !(0. ..=1.).contains(&self.tap)
            || self
                .gap
                .is_some_and(|(a, b)| !(a >= 0. && b > 0. && a.is_finite() && b.is_finite()))
            || self.bias.is_some_and(|b| b.abs() > 0.5 || !b.is_finite())
        {
            return Err("invalid preparation");
        }
        self.load.validate(1. / self.n as f64)?;
        let lengths = self.arms.map(|s| s * self.n as f64 / C);
        if !lengths
            .iter()
            .all(|&x| x.fract() == 0. && x >= self.n as f64 / 2. && x <= self.n as f64 * 16.)
        {
            return Err("each resting arm must have a whole number of cells and fit the sheet");
        }
        Ok(lengths.map(|x| x as usize))
    }
}

/// Full mechanical and optical inventory of a cross-section. The source
/// and recipient live inside the evolution. Escaped beams coast freely.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inventory {
    pub front: f64,
    pub receiver: f64,
    pub source: Lamp,
    pub outgoing: [f64; 2],
    pub back: f64,
    pub axial: f64,
    pub steering: [Vector; 2],
    pub kinetic: [f64; 2],
    pub in_faces: f64,
    pub in_bends: f64,
    pub in_arms: f64,
    pub in_span: f64,
    pub optical_p: Vector,
    /// Signed momentum of the light currently in each turn.
    pub bend_p: [Vector; 2],
    /// Horizontal light still in flight, by direction.
    pub crossing: [f64; 2],
    pub slip: [f64; 2],
    pub width: f64,
}
impl Inventory {
    pub fn skin(self) -> f64 {
        self.front + self.back
    }
    pub fn guides(self) -> f64 {
        self.kinetic.iter().sum()
    }
    pub fn light(self) -> f64 {
        self.in_faces + self.in_bends + self.in_arms + self.in_span
    }
    pub fn energy(self) -> f64 {
        self.skin()
            + self.guides()
            + self.light()
            + self.receiver
            + self.source.energy()
            + self.outgoing.iter().sum::<f64>()
    }
    pub fn momentum(self) -> Vector {
        self.optical_p
            + self.steering[0]
            + self.steering[1]
            + Vector::Z
                * (self.axial + self.source.axial + (self.outgoing[1] - self.outgoing[0]) / C)
    }
}

#[derive(Default, Debug, Clone)]
pub struct Reading {
    pub incident: [f64; 2],
    pub missed: [f64; 2],
    pub across: [f64; 2],
    /// The only light physically taken by the emitter. No clock or port IDs.
    pub received: Vec<f64>,
    /// Per-cell diagnostics for the laboratory. Values are densities.
    pub cells: Vec<Exchange>,
}

impl Reading {
    /// Local absorbed energy per unit time on this detector cell.
    /// h=1/n, independent of the number of previous samples.
    pub fn absorbed_power(&self, n: usize) -> f64 {
        self.received.iter().copied().collect::<Sum>().get() * n as f64
    }
}

#[derive(Clone, Debug)]
pub struct Harp {
    setup: Setup,
    slip: [Sum; 2],
    skins: [Skin; 2],
    faces: [Face; 2],
    guides: [Corner; 2],
    out: [Arm; 2],
    back: [Arm; 2],
    spans: [Span; 2],
    lamp: Lamp,
    pairs: Vec<Pair>,
    // Energy of free light leaving in -z and +z, never read back.
    outgoing: [Sum; 2],
}

impl Harp {
    pub fn new(setup: Setup) -> Result<Self> {
        let lengths = setup.check()?;
        let n = setup.n;
        let h = 1. / n as f64;
        let mut faces = [Face::new(n, 0), Face::new(n, 1)];
        let mut back = lengths.map(Arm::new);
        let amp = |i: usize| 2. * (2. * PI * ((i as f64 + 0.5) * h - 0.25)).cos();
        let mut field = (0..n / 2).map(|j| {
            Plane(
                (0..n / 2)
                    .map(|i| {
                        let (k, factor) = if let Some(b) = setup.bias {
                            (
                                i.min(n / 2 - 1 - i),
                                if i < n / 4 { 1. - b } else { 1. + b },
                            )
                        } else {
                            (i, 1.)
                        };
                        let u = setup.dose.sqrt() * amp(k) * amp(j) * h.sqrt();
                        u * u * h * factor
                    })
                    .collect(),
            )
        });
        faces[0].depth[0] = field.next().unwrap();
        back[0].prepare(field);
        Ok(Self {
            setup,
            slip: Default::default(),
            skins: [Skin::new(n), Skin::new(n)],
            faces,
            back,
            guides: std::array::from_fn(|i| Corner::new(n / 8, i, 1. / setup.mass)),
            out: lengths.map(Arm::new),
            spans: [Span::new(n), Span::new(n)],
            lamp: Lamp {
                axial: -setup.dose / C,
                spin: 0.,
            },
            pairs: vec![setup.load.initial(); 2 * n],
            outgoing: Default::default(),
        })
    }
    pub fn setup(&self) -> Setup {
        self.setup
    }
    pub fn pairs(&self) -> &[Pair] {
        &self.pairs
    }
    pub fn lamp(&self) -> Lamp {
        self.lamp
    }
    pub fn receiver_energy(&self) -> f64 {
        self.pairs
            .iter()
            .map(|&x| self.setup.load.density(x))
            .collect::<Sum>()
            .get()
            / self.setup.n as f64
    }
    pub fn local_speed(&self, i: usize) -> f64 {
        let k = 7 * self.setup.n + i;
        self.skins[0].speed(k) - self.skins[1].speed(k)
    }
    pub fn skins(&self) -> &[Skin; 2] {
        &self.skins
    }
    pub fn width(&self) -> f64 {
        self.spans[0].width() * C / self.setup.n as f64
    }
    pub fn displacement(&self) -> [f64; 2] {
        self.slip.map(Sum::get)
    }
    pub fn steering_momenta(&self) -> [Vector; 2] {
        self.guides.each_ref().map(|g| g.momentum)
    }
    pub fn inventory(&self) -> Inventory {
        let mut s = Inventory {
            receiver: self.receiver_energy(),
            source: self.lamp,
            outgoing: self.outgoing.map(Sum::get),
            front: self.skins[0].energy(),
            back: self.skins[1].energy(),
            axial: self.skins.iter().map(Skin::momentum).sum(),
            steering: self.steering_momenta(),
            slip: self.displacement(),
            kinetic: self.guides.each_ref().map(Corner::energy),
            width: self.width(),
            ..Default::default()
        };
        for i in 0..2 {
            let sign = if i == 0 { 1. } else { -1. };
            let f = &self.faces[i];
            for (cell, &mu) in f.depth.iter().zip(&f.mu) {
                let e = cell.energy();
                s.in_faces += e;
                s.optical_p.z += e * mu / C;
            }
            for lane in &self.guides[i].passages {
                for (cell, &u) in lane.depth.iter().zip(&lane.directions) {
                    let e = cell.energy();
                    s.in_bends += e;
                    s.optical_p += u * (e / C);
                    s.bend_p[i] += u * (e / C)
                }
            }
            let (o, b) = (self.out[i].energy(), self.back[i].energy());
            s.in_arms += o + b;
            s.optical_p.z += sign * (b - o) / C;
            let x = self.spans[i].energy();
            s.in_span += x;
            s.crossing[i] = x;
            s.optical_p.x += sign * x / C;
        }
        s
    }

    /// Diagnostic branch only. Hand back all the motion removed so a
    /// replacement can be compared at equal total cost.
    pub fn intervene(&mut self, which: Intervention) -> Result<f64> {
        if which == Intervention::Disconnect {
            self.setup.load.gear = 0.;
            return Ok(0.);
        }
        if !matches!(which, Intervention::Replace | Intervention::Untouched) {
            match self.setup.load.spring {
                Spring::Harmonic { .. } => (),
                // Require both positions to be slack before making any
                // changes. No spring energy can enter with the sign.
                Spring::Guarded { gap, .. } if self.pairs.iter().all(|x| x.q.abs() <= gap) => (),
                _ => return Err("phase control requires harmonic motion clear of any stop"),
            }
        }
        let cost = if which == Intervention::Replace {
            self.receiver_energy()
        } else {
            0.
        };
        for x in &mut self.pairs {
            match which {
                Intervention::Untouched => (),
                Intervention::ReverseQ => x.q = -x.q,
                Intervention::ReverseP => x.p = -x.p,
                Intervention::ReverseBoth => {
                    x.q = -x.q;
                    x.p = -x.p;
                }
                Intervention::Replace => *x = self.setup.load.initial(),
                Intervention::Disconnect => unreachable!(),
            }
        }
        Ok(cost)
    }

    /// A comparison with the rest of the flight collected in a copy.
    /// The collector must book this energy and momentum outside that copy.
    pub fn collect(&mut self) -> Result<(f64, Vector)> {
        let inv = self.inventory();
        if inv.in_bends > 0. || inv.in_faces > 0. || inv.light() <= 0. {
            return Err("requires an isolated flight");
        }
        for arm in self.back.iter_mut().chain(&mut self.out) {
            arm.clear()
        }
        for span in &mut self.spans {
            span.clear()
        }
        Ok((inv.light(), inv.optical_p))
    }

    /// No incident light or date is accepted. Measurements only travel out.
    /// Discard a partially advanced state on an integration error.
    pub fn step(&mut self) -> Result<Reading> {
        let s = self.setup;
        let n = s.n;
        let h = 1. / n as f64;
        let [front, back] = &mut self.skins;
        let mut r = Reading {
            incident: self.faces.each_ref().map(|f| f.depth[0].energy()),
            cells: Vec::with_capacity(2 * n),
            ..Default::default()
        };
        let exits = [self.faces[0].turn(front, n)?, self.faces[1].turn(front, n)?];
        // Both optical patches are disjoint from this strip.
        for (k, x) in self.pairs.iter_mut().enumerate() {
            let i = 7 * n + k;
            let u = front.speed(i) - back.speed(i);
            let exchange = s.load.meet(x, u, h)?;
            if exchange.j != 0. {
                front.add(i, -exchange.j);
                back.add(i, exchange.j);
            }
            r.cells.push(exchange);
        }
        front.advance();
        back.advance();
        let (a, u) = self.guides[0].turn()?;
        let (b, v) = self.guides[1].turn()?;
        let mut leaving = [a, b];
        let vx = [u.x, v.x];
        for (i, exit) in exits.into_iter().enumerate() {
            let other = 1 - i;
            let sign = if i == 0 { 1. } else { -1. };
            let transverse = std::mem::take(&mut leaving[i][i]);
            r.across[i] = transverse.energy();
            let flight = self.spans[i].fly(transverse, sign * vx[i], sign * vx[other])?;
            self.guides[other].passages[i].depth[0] = flight;
            self.slip[i].add(h * vx[i]);
            let mut entrance = self.out[i].fly(exit);
            if let Some((gap, edge)) = s.gap {
                let miss = ((self.slip[i].get().abs() - gap) / edge).clamp(0., 1.);
                r.missed[i] = entrance.release(miss)?.into_iter().collect::<Sum>().get();
                self.outgoing[i].add(r.missed[i]);
            }
            self.guides[i].passages[i].depth[0] = entrance;
            let mut returning = std::mem::take(&mut leaving[i][other]);
            if i == 0 {
                r.received = returning.release(s.tap)?;
                self.lamp
                    .take(r.received.iter().copied().collect::<Sum>().get())?;
            }
            self.faces[i].depth[0] = self.back[i].fly(returning);
        }
        Ok(r)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intervention {
    Untouched,
    ReverseQ,
    ReverseP,
    ReverseBoth,
    Replace,
    Disconnect,
}
