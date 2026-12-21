#![forbid(unsafe_code)]
//! Light, motion, loose matter and two opposed streams of bound matter.
//! Neither the material nor a flying mass keeps a record of a payment.
pub use aether_foam::{Beam, Event, Material, Motion, Pickup, Ray, H, V};
pub mod bench;
pub mod readout;
mod transport;
pub use transport::{Flow, Seam, Wave};

/// One dose of loose matter has eight equal parts. A fragment owns four.
/// This lets collisions deposit exactly halfway between quarter sites.
pub const DOSE: u64 = 8;
pub const RESOLUTION: usize = 4;
pub const HALF: u64 = DOSE / 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Capture {
    /// Signed sine of the rotation of incident energy into velocity.
    Mix(f64),
    /// Same attenuation of old velocity, incoming product wholly heated.
    Matched(f64),
    /// Counter-streams pass through one another without capture.
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Law {
    pub foam: Material,
    /// Number of quarter-site flights in a single optical contact.
    pub hops: usize,
    pub capture: Capture,
}

impl Default for Law {
    fn default() -> Self {
        Self {
            foam: Material {
                restitution: 0.,
                ..Material::engine()
            },
            hops: 2,
            capture: Capture::Mix(0.5),
        }
    }
}
impl Law {
    pub fn validate(self) {
        self.foam.validate();
        assert!((1..=8).contains(&self.hops));
        if let Capture::Mix(s) | Capture::Matched(s) = self.capture {
            assert!(s.abs() <= 1.);
        }
    }
    pub fn speed(self) -> f64 {
        self.hops as f64 / RESOLUTION as f64
    }
    pub fn mass(self) -> f64 {
        2. * self.foam.quantum / self.speed().powi(2)
    }
    pub fn kinetic(self, amount: u64) -> f64 {
        self.foam.quantum * (amount as f64 / DOSE as f64)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub motion: Motion,
    pub loose: u64,
    /// Passive heat. It cannot pay a load or affect the future dynamics.
    pub heat: f64,
}
impl Site {
    /// Mix the arrived kinetic energy with a single internal mode once.
    /// Identical matter from different impacts carries no source label.
    pub fn settle(&mut self, law: Law, amount: u64) -> Impact {
        if amount == 0 {
            return Impact::default();
        }
        let before = self.motion;
        let v = before.speed();
        let k = law.kinetic(amount);
        let (next, waste) = match law.capture {
            Capture::Mix(0.) => (v, k),
            Capture::Mix(s) => {
                let c = (1. - s * s).sqrt();
                (c * v + s * k.sqrt(), (c * k.sqrt() - s * v).powi(2))
            }
            Capture::Matched(s) => ((1. - s * s).sqrt() * v, k + s * s * v * v),
            Capture::Pass => unreachable!("passing matter cannot settle"),
        };
        // Reconstruct from the retained strain. Adding (next - v)/2 to
        // each old component can erase next when the old speed is large.
        // A pure heat sink leaves even the smallest moving tail untouched.
        if next != v {
            let strain = before.right - before.left;
            self.motion.right = 0.5 * (next + strain);
            self.motion.left = 0.5 * (next - strain);
        }
        self.heat += waste;
        self.loose += amount;
        Impact {
            amount,
            incident: k,
            prior: before,
            after: self.motion,
            heat: waste,
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Impact {
    pub amount: u64,
    pub incident: f64,
    pub prior: Motion,
    pub after: Motion,
    pub heat: f64,
}
impl Impact {
    pub fn gain(self) -> f64 {
        self.after.energy() - self.prior.energy()
    }
}

/// The laboratory can total the instantaneous state without giving a
/// receipt to any of the loads. Momentum refers to moving mass on the guide.
#[derive(Default, Clone, Copy, Debug)]
pub struct State {
    pub loose: u64,
    pub flying: u64,
    pub motion: f64,
    pub kinetic: f64,
    pub heat: f64,
    pub momentum: f64,
}
impl State {
    pub fn amount(self) -> u64 {
        self.loose + self.flying
    }
    pub fn energy(self) -> f64 {
        self.motion + self.kinetic + self.heat
    }
    pub fn usable(self) -> f64 {
        self.motion + self.kinetic
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    law: Law,
    pub sites: Vec<Site>,
    pub stream: Vec<Flow>,
}

impl Sheet {
    pub fn new(n: usize, law: Law, loose: u64) -> Self {
        assert!(n >= 3);
        law.validate();
        Self {
            law,
            sites: vec![
                Site {
                    loose,
                    ..Site::default()
                };
                n
            ],
            stream: vec![Flow::default(); RESOLUTION * n],
        }
    }
    pub fn law(&self) -> Law {
        self.law
    }
    pub fn state(&self) -> State {
        let mut state = State::default();
        for s in &self.sites {
            state.loose += s.loose;
            state.motion += s.motion.energy();
            state.heat += s.heat;
        }
        let (mut right, mut left) = (0_u64, 0_u64);
        for p in &self.stream {
            right += p.right;
            left += p.left
        }
        state.flying = HALF * (right + left);
        state.kinetic = self.law.kinetic(state.flying);
        state.momentum = (right as f64 - left as f64) * self.law.mass() * 0.5 * self.law.speed();
        state
    }

    /// Only current beams and terminal connections enter a contact.
    pub fn illuminate(
        &mut self,
        mut front: impl FnMut(usize) -> (Beam, bool),
        mut read: impl FnMut(usize, Event),
    ) {
        for (i, site) in self.sites.iter_mut().enumerate() {
            let (beam, on) = front(i);
            let paid = self
                .law
                .foam
                .encounter(&mut site.motion, beam, on && site.loose >= DOSE);
            site.heat += paid.dump;
            if paid.paid() {
                site.loose -= DOSE;
                let p = &mut self.stream[RESOLUTION * i];
                p.right += 1;
                p.left += 1;
            }
            read(i, paid);
        }
    }

    /// One full barrier on a closed ring. All captures follow transport.
    pub fn step(
        &mut self,
        front: impl FnMut(usize) -> (Beam, bool),
        read: impl FnMut(usize, Event),
        land: impl FnMut(usize, Impact),
    ) {
        self.illuminate(front, read);
        self.transport(land);
    }

    /// Complete the closed-ring step after local illumination.
    pub fn transport(&mut self, mut land: impl FnMut(usize, Impact)) {
        self.waves(self.wave_edges().loop_back());
        let mut deposit = vec![0; self.sites.len()];
        for _ in 0..self.law.hops {
            let spill = self.fly(self.particle_edges().loop_back(), &mut deposit);
            deposit[0] += spill;
        }
        for (i, (s, a)) in self.sites.iter_mut().zip(deposit).enumerate() {
            land(i, s.settle(self.law, a));
        }
    }
}
