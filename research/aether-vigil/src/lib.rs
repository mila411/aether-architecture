#![forbid(unsafe_code)]
//! Two coupled motions and an always-open optical instrument.
//! No contact ordinal, source identity, arrival test or observation window.
pub mod circulation;
pub mod duet;
pub mod lab;
pub mod optics;
pub mod returning;
pub use aether_wake::{Pair, X, ZERO};
use std::ops::{Add, Mul, Neg};

/// Two perpendicular components, each with two signed quadratures.
/// For a report the two components are the two output arms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray(pub Pair, pub Pair);
pub const DARK: Ray = Ray(ZERO, ZERO);
pub const H: Ray = Ray(X, ZERO);
pub const V: Ray = Ray(ZERO, X);

impl Ray {
    pub fn energy(self) -> f64 {
        self.0.power() + self.1.power()
    }
    pub fn turn(self, h: f64) -> Self {
        Self(self.0.turn(h), self.1.turn(h))
    }
    pub fn mix(self, other: Self, fraction: f64) -> (Self, Self) {
        let (a, b) = self.0.mix(other.0, fraction);
        let (c, d) = self.1.mix(other.1, fraction);
        (Self(a, c), Self(b, d))
    }
    /// A lossless relative phase shift and balanced combiner.
    pub fn circular(self) -> Self {
        let q = Pair(-self.1 .1, self.1 .0);
        Self(self.0 + q, self.0 - q) * std::f64::consts::FRAC_1_SQRT_2
    }
    pub fn pressure(self) -> f64 {
        self.0.power() - self.1.power()
    }
    pub fn components(self) -> [f64; 4] {
        [self.0 .0, self.0 .1, self.1 .0, self.1 .1]
    }
    pub fn from_components([a, b, c, d]: [f64; 4]) -> Self {
        Self(Pair(a, b), Pair(c, d))
    }
}
impl Add for Ray {
    type Output = Self;
    fn add(self, v: Self) -> Self {
        Self(self.0 + v.0, self.1 + v.1)
    }
}
impl Mul<f64> for Ray {
    type Output = Self;
    fn mul(self, v: f64) -> Self {
        Self(self.0 * v, self.1 * v)
    }
}
impl Neg for Ray {
    type Output = Self;
    fn neg(self) -> Self {
        self * (-1.)
    }
}

pub const FLOOR: f64 = 1. / 4096.;
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub inlet: f64,
    pub exchange: f64,
    pub aperture: f64,
    pub turn: f64,
    pub twist: f64,
    pub floor: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            inlet: 1. / 8.,
            exchange: 1. / 64.,
            aperture: 1. / 32.,
            turn: 0.05,
            twist: 1. / 16.,
            floor: FLOOR,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Motion {
    pub near: Ray,
    pub far: Ray,
}
impl Motion {
    pub fn energy(self) -> f64 {
        self.near.energy() + self.far.energy()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    pub reflection: Ray,
    /// The whole tap before the analyser. Do not count it a second time.
    pub tap: Ray,
    pub report: Ray,
    pub dump: Ray,
}
impl Output {
    pub fn light(self) -> f64 {
        self.reflection.energy() + self.report.energy() + self.dump.energy()
    }
    /// The laboratory reads the illuminated arm. Darkness is undecided.
    pub fn arm(self) -> i8 {
        if self.report.0.power() > 0. {
            1
        } else if self.report.1.power() > 0. {
            -1
        } else {
            0
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Witness {
    pub motion: Motion,
    pub material: Material,
}
impl Witness {
    /// Every contact executes this law, even for a zero field. No threshold
    /// controls the movement or determines whether to look at the inlet.
    pub fn contact(&mut self, light: Ray) -> Output {
        let m = self.material;
        let w = &mut self.motion;
        let reflection;
        (w.near, reflection) = w.near.mix(light, m.inlet);
        for z in [&mut w.near, &mut w.far] {
            *z = z.turn(m.turn + m.twist * z.energy());
        }
        (w.near, w.far) = w.near.mix(w.far, m.exchange);
        let tap;
        (w.far, tap) = w.far.mix(DARK, m.aperture);
        let (report, dump) = balance(tap.circular(), m.floor);
        Output {
            reflection,
            tap,
            report,
            dump,
        }
    }
}

/// The two illuminated arms exert opposite pressures. A mechanical yield
/// opens a fraction of the stronger arm. All other power leaves as waste.
pub fn balance(arms: Ray, floor: f64) -> (Ray, Ray) {
    assert!(floor.is_finite() && floor >= 0.);
    let release = |strong: Pair, weak: Pair| {
        let power = strong.power();
        let excess = power - weak.power() - floor;
        if excess <= 0. {
            (ZERO, strong)
        } else {
            (
                strong * (excess / power).sqrt(),
                strong * ((power - excess) / power).sqrt(),
            )
        }
    };
    let (x, u) = release(arms.0, arms.1);
    let (y, v) = release(arms.1, arms.0);
    (Ray(x, y), Ray(u, v))
}
