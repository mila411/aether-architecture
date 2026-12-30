//! A differential transmitter on the new detector. Two equally
//! loaded strands carry opposite components. Each termination sees
//! just a local velocity difference and the waves that arrive there.
use crate::{
    bench::{rate, Fixture, Material, MARK},
    Instrument, Joint, Payment, State, Tap,
};
use aether_harp::{Result, Sum};

#[derive(Debug, Clone, Copy)]
pub struct Load {
    /// Each of two freely moving halves has mass 2*mu.
    pub mu: f64,
    pub spring: f64,
    /// Dry threshold in marks.
    pub drag: f64,
    pub impedance: f64,
    /// Insert a matched slip contact at both far terminals.
    pub matched: bool,
    /// One-way cells at mesh 1, each lasting 1/64 time units.
    pub length: usize,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct End {
    pub y: f64,
    pub speed: f64,
}
impl Load {
    pub fn energy(self, r: End) -> f64 {
        0.5 * (self.mu * r.speed.powi(2) + self.spring * r.y.powi(2))
    }
    fn advance(self, r: &mut End, h: f64, a: f64) -> (f64, f64, f64, f64) {
        let old = *r;
        let z = if self.matched {
            self.impedance
        } else {
            2. * self.impedance
        };
        let rhs = self.mu * old.speed + h * (z * a - self.spring * old.y);
        let cap = h * self.drag * MARK;
        let d = self.mu + 0.5 * h * (0.5 * z + h * self.spring);
        r.speed = (rhs - rhs.clamp(-cap, cap)) / d;
        r.y += h * r.speed;
        (
            if self.matched {
                0.25 * r.speed
            } else {
                0.5 * r.speed - a
            },
            if self.matched {
                2. * h * self.impedance * (a - 0.25 * r.speed).powi(2)
            } else {
                0.
            },
            cap * r.speed.abs(),
            0.5 * self.mu * (r.speed - old.speed).powi(2),
        )
    }
}
pub fn even() -> Fixture {
    Fixture::fall(Material::new(0.125, 0.001953125, 0.03125, 64., 0.65625)).mount(Tap::Centre)
}

#[derive(Debug, Clone)]
pub struct Wire {
    joint: Joint,
    near: State,
    load: Load,
    far: End,
    lines: Vec<[f64; 2]>,
    head: usize,
}
#[derive(Debug, Clone, Copy)]
pub struct Pulse {
    pub pay: Payment,
    pub incoming: [f64; 2],
    pub sent: [f64; 2],
    pub slip: f64,
    pub dry: f64,
    pub numerical: f64,
    pub error: f64,
}
impl Wire {
    pub fn new(f: Fixture, side: usize, l: Load, q: usize) -> Result<Self> {
        if side > 1
            || !(1..=1024).contains(&l.length)
            || !(1. / 65536. ..=65536.).contains(&l.mu)
            || !(0. ..=65536.).contains(&l.spring)
            || !(0. ..=1.).contains(&(l.drag * MARK))
        {
            return Err("invalid load");
        }
        let (j, initial) = f.build(q)?;
        Ok(Self {
            joint: Joint::build(j.instrument(), rate(q)?, [0.; 2], l.impedance)?,
            near: initial[side],
            load: l,
            far: End::default(),
            lines: vec![[0.; 2]; q * l.length],
            head: 0,
        })
    }
    pub fn instrument(&self) -> Instrument {
        self.joint.instrument()
    }
    pub fn near(&self) -> State {
        self.near
    }
    pub fn far(&self) -> End {
        self.far
    }
    pub fn energies(&self) -> [f64; 3] {
        let mut line = Sum::default();
        for [a, b] in &self.lines {
            line.add(a * a + b * b)
        }
        [
            self.instrument().energy(&self.near),
            2. * self.load.impedance * self.joint.h * line.get(),
            self.load.energy(self.far),
        ]
    }
    pub fn advance(&mut self) -> Result<Pulse> {
        let [outward, home] = self.lines[self.head];
        let l = self.load;
        let h = self.joint.h;
        let old = l.energy(self.far);
        let (pay, forward) = self.joint.paid(&mut self.near, [0.; 2], home)?;
        let (back, slip, dry, numerical) = l.advance(&mut self.far, h, outward);
        let sent = if l.impedance == 0. {
            [0.; 2]
        } else {
            [forward, back]
        };
        self.lines[self.head] = sent;
        self.head = (self.head + 1) % self.lines.len();
        let error = l.energy(self.far) - old + dry + numerical + slip
            - 2. * h * l.impedance * (outward * outward - back * back);
        if error.abs() > 1e-12 || !error.is_finite() {
            return Err("wire imbalance");
        }
        Ok(Pulse {
            pay,
            incoming: [home, outward],
            sent,
            slip,
            dry,
            numerical,
            error,
        })
    }
    /// At rest rigid ends reflect -a. Matched ends emit zero.
    /// Test the largest possible load on either end in both signs.
    pub fn margins(&self) -> Option<[f64; 3]> {
        let m = self.instrument();
        if !m.holds(&self.near) || self.far.speed != 0. {
            return None;
        }
        let peak = self
            .lines
            .iter()
            .flatten()
            .fold(0_f64, |p, a| p.max(a.abs()));
        let kick = 2. * self.load.impedance * peak;
        let force = m.reader.spring * self.near.y[2]
            - m.reader.stiffness * m.reader.compression(&self.near);
        let near = m.reader.friction - force.abs() - kick;
        let far = self.load.drag * MARK
            - (self.load.spring * self.far.y).abs()
            - if self.load.matched { 0.5 * kick } else { kick };
        Some([near, far, peak])
    }
}
