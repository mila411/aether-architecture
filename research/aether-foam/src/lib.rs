#![forbid(unsafe_code)]
//! A receiver exists only during the overlap of two travelling motions.
//! Only the updated Motion is ever forwarded to the next encounter.
pub use aether_shoal::{Beam, Boundary, Motion, Ray, DARK, H, V};
pub mod bench;
mod water;
pub use water::{Edges, Incoming, Water};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pickup {
    Odd,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub pressure: f64,
    pub conversion: f64,
    pub spread: f64,
    pub stride: usize,
    pub pickup: Pickup,
    pub quantum: f64,
    pub restitution: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            pressure: 0.125,
            conversion: 0.5,
            spread: 0.125,
            stride: 2,
            pickup: Pickup::Odd,
            quantum: 1. / 64.,
            restitution: 0.,
        }
    }
}
impl Material {
    pub fn engine() -> Self {
        Self {
            pickup: Pickup::Both,
            quantum: 0.125,
            restitution: 1.,
            ..Self::default()
        }
    }
    pub fn validate(self) {
        assert!(self.pressure.is_finite() && self.pressure >= 0.);
        assert!((0.0..=1.).contains(&self.conversion));
        assert!((0.0..=0.5).contains(&self.spread));
        assert!(matches!(self.stride, 1 | 2));
        assert!(self.quantum.is_finite() && self.quantum > 0.);
        assert!((0.0..=1.).contains(&self.restitution));
    }
}

/// One instant of outgoing light on either face, in signed modes.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub even: f64,
    pub odd: f64,
}
impl Light {
    pub fn power(self) -> f64 {
        self.even * self.even + self.odd * self.odd
    }
    pub fn ray(self) -> Ray {
        H * self.even + V * self.odd
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Event {
    pub reflected: Ray,
    pub light: Light,
    pub active: bool,
    pub offer: f64,
    pub work: f64,
    pub recoil: f64,
    pub dump: f64,
}
impl Event {
    pub fn paid(self) -> bool {
        self.work > 0.
    }
    pub fn spent(self) -> f64 {
        self.reflected.energy() + self.light.power() + self.work + self.dump
    }
}

impl Material {
    /// Full pressure exchange on one face. No bypass, optical delay or
    /// permanent aperture. This is the opaque limit of Shoal's contact.
    fn press(self, m: &mut Motion, x: Beam) -> Ray {
        let e = x.ray.energy();
        if e == 0. {
            return DARK;
        }
        let v = m.speed();
        let a = if x.back {
            -self.pressure
        } else {
            self.pressure
        };
        let b = a * a * e;
        let c = (1. - b) / (1. + b);
        let k = 2. * a / (1. + b);
        let delta = 0.5 * k * e * (1. - a * v);
        m.right += delta;
        m.left += delta;
        x.ray * (c - k * v)
    }

    /// The receiver has no name, position, internal storage or clock.
    /// A disconnected load absorbs its share without doing work.
    pub fn encounter(self, m: &mut Motion, x: Beam, connected: bool) -> Event {
        let reflected = self.press(m, x);
        if self.conversion == 0. || m.right == 0. || m.left == 0. {
            return Event {
                reflected,
                ..Event::default()
            };
        }
        // Normalise before squaring to keep small moving tails resolvable.
        let scale = m.right.abs().max(m.left.abs());
        let (r, l) = (m.right / scale, m.left / scale);
        let overlap = 2. * r * l / (r * r + l * l);
        let gain = (0.5 * self.conversion).sqrt() * overlap;
        let light = Light {
            even: gain * m.speed(),
            odd: gain * (m.right - m.left),
        };
        let offer = match self.pickup {
            Pickup::Odd => light.odd.powi(2),
            Pickup::Both => light.power(),
        };
        let work = if connected && offer >= self.quantum {
            self.quantum
        } else {
            0.
        };
        let recoil = if work > 0. {
            self.restitution * (offer - work)
        } else {
            0.
        };
        // The unused load-facing power is lost to a matched absorber.
        let dump = (light.power() - work - recoil).max(0.);
        let fraction = self.conversion * overlap * overlap;
        let returned = if recoil > 0. { recoil / m.energy() } else { 0. };
        let keep = (1. - fraction + returned).sqrt();
        m.right *= keep;
        m.left *= keep;
        Event {
            reflected,
            light,
            active: true,
            offer,
            work,
            recoil,
            dump,
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Ledger {
    pub input: f64,
    pub reflected: f64,
    pub emitted: f64,
    pub work: f64,
    pub dump: f64,
    pub recoil: f64,
    pub heat: f64,
    pub escape: f64,
}
impl Ledger {
    pub fn record(&mut self, x: Beam, y: Event) {
        self.input += x.ray.energy();
        self.reflected += y.reflected.energy();
        self.emitted += y.light.power();
        self.work += y.work;
        self.dump += y.dump;
        self.recoil += y.recoil;
    }
    pub fn add(&mut self, b: Self) {
        self.input += b.input;
        self.reflected += b.reflected;
        self.emitted += b.emitted;
        self.work += b.work;
        self.dump += b.dump;
        self.recoil += b.recoil;
        self.heat += b.heat;
        self.escape += b.escape;
    }
    /// Recoil has already been returned to motion.
    pub fn spent(&self) -> f64 {
        self.reflected + self.emitted + self.work + self.dump + self.heat + self.escape
    }
}

/// Velocity of a unit mass discharged by the load. Independent of the
/// optical trace at the other exit. Its kinetic energy is the work term.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Ejection {
    pub x: f64,
    pub y: f64,
}
impl Ejection {
    pub fn energy(self) -> f64 {
        0.5 * (self.x * self.x + self.y * self.y)
    }
}
impl Material {
    /// The part of the load-facing field which actually powered the load.
    /// A disconnected or underpowered site cannot eject a mass.
    pub fn eject(self, y: Event) -> Option<Ejection> {
        if !y.paid() {
            return None;
        }
        let k = (2. * y.work / y.offer).sqrt();
        Some(Ejection {
            x: match self.pickup {
                Pickup::Odd => 0.,
                Pickup::Both => k * y.light.even,
            },
            y: k * y.light.odd,
        })
    }
    /// Upper bound on any one offer before another injection of light.
    pub fn ceiling(self, motion: f64) -> f64 {
        0.5 * self.conversion * motion
    }
}
