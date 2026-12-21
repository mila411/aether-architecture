#![forbid(unsafe_code)]
//! A line of actual motions. Two real numbers per site survive a contact.
//! No work, heat, time, remembered angle, impulse history or envelope.
pub mod guide;
pub mod history;
pub mod lab;
pub mod opposite;
use std::ops::{Add, Mul, Sub};

pub const N: usize = 12;
pub type Line = Ring<N>;

/// Orthogonal signed components of a single motion, or of a ray.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair(pub f64, pub f64);

pub const ZERO: Pair = Pair(0., 0.);
pub const X: Pair = Pair(1., 0.);

impl Pair {
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn power(self) -> f64 {
        self.dot(self)
    }
    /// Rational rotation by 2 atan(h). Its inverse uses -h.
    pub fn turn(self, h: f64) -> Self {
        let t = h * h;
        let c = (1. - t) / (1. + t);
        let s = 2. * h / (1. + t);
        Self(c * self.0 - s * self.1, s * self.0 + c * self.1)
    }
    /// Passive two-port coupling. Both arms have to be accounted for.
    pub fn mix(self, b: Self, fraction: f64) -> (Self, Self) {
        assert!((0.0..=1.0).contains(&fraction));
        let s = fraction.sqrt();
        let c = (1. - fraction).sqrt();
        (self * c + b * s, b * c - self * s)
    }
}
impl Add for Pair {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Pair {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f64> for Pair {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        Self(self.0 * b, self.1 * b)
    }
}

pub fn power(v: &[Pair]) -> f64 {
    v.iter().map(|z| z.power()).sum()
}

/// Uniform constitutive parameters, supplied afresh to the update.
#[derive(Clone, Copy, Debug)]
pub struct Law {
    pub twist: f64,
    pub constant: f64,
    pub link: f64,
    pub out: f64,
    pub leak: f64,
    pub reverse: bool,
}
impl Default for Law {
    fn default() -> Self {
        Self {
            twist: 1.,
            constant: 0.,
            link: 0.2,
            out: 0.04,
            leak: 0.,
            reverse: false,
        }
    }
}
impl Law {
    pub fn linear() -> Self {
        Self {
            twist: 0.,
            ..Self::default()
        }
    }
    fn check(self) {
        assert!((0.0..=1.).contains(&self.out) && (0.0..=1.).contains(&self.leak));
        assert!([self.twist, self.constant, self.link]
            .iter()
            .all(|x| x.is_finite() && x.abs() <= 1e6));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring<const S: usize>(pub [Pair; S]);

#[derive(Clone, Copy, Debug)]
pub struct Emission<const S: usize> {
    pub bonds: [Pair; S],
    pub leak: [Pair; S],
}
impl<const S: usize> Emission<S> {
    pub fn energy(&self) -> f64 {
        power(&self.bonds) + power(&self.leak)
    }
}

impl<const S: usize> Ring<S> {
    pub fn still() -> Self {
        assert!(S >= 2 && S % 2 == 0);
        Self([ZERO; S])
    }
    /// A lab write exchanges the whole incident field with the old state.
    pub fn swap(&mut self, field: [Pair; S]) -> [Pair; S] {
        assert!(power(&field) <= 1e10);
        std::mem::replace(&mut self.0, field)
    }
    pub fn energy(&self) -> f64 {
        power(&self.0)
    }
    pub fn mean(&self) -> Pair {
        self.0.iter().copied().fold(ZERO, |a, b| a + b) * (1. / S as f64)
    }
    pub fn common(&self) -> f64 {
        self.mean().power() * S as f64
    }
    pub fn contrast(&self) -> f64 {
        let mean = self.mean();
        self.0.iter().map(|v| (*v - mean).power()).sum()
    }
    pub fn adjacent(&self) -> f64 {
        self.0
            .iter()
            .enumerate()
            .map(|(i, v)| v.dot(self.0[(i + 1) % S]))
            .sum()
    }
    pub fn peak(&self) -> f64 {
        self.0.iter().map(|v| v.power()).fold(0., f64::max)
    }
    /// The only update in free flight. Adjacent pairs never share a site
    /// within a pass. Mean and difference are half-sums, so the latter
    /// contributes twice its squared length to the pair energy.
    pub fn step(&mut self, law: Law) -> Emission<S> {
        law.check();
        assert!(S >= 2 && S % 2 == 0);
        let mut light = Emission {
            bonds: [ZERO; S],
            leak: [ZERO; S],
        };
        for z in &mut self.0 {
            *z = z.turn(law.constant + law.twist * z.power());
        }
        let send = (2. * law.out).sqrt();
        let keep = (1. - law.out).sqrt();
        for parity in [usize::from(law.reverse), usize::from(!law.reverse)] {
            for i in (parity..S).step_by(2) {
                let j = (i + 1) % S;
                let a = (self.0[i] + self.0[j]) * 0.5;
                let d = ((self.0[i] - self.0[j]) * 0.5).turn(-law.link);
                light.bonds[i] = d * send;
                self.0[i] = a + d * keep;
                self.0[j] = a - d * keep;
            }
        }
        if law.leak > 0. {
            for (z, y) in self.0.iter_mut().zip(&mut light.leak) {
                (*z, *y) = z.mix(ZERO, law.leak);
            }
        }
        light
    }

    /// Laboratory inverse of one contact given all the light it exported.
    /// Neither an observer nor the free motion gets these old fields back.
    pub fn undo(&mut self, law: Law, light: &Emission<S>) {
        law.check();
        assert!(S >= 2 && S % 2 == 0);
        for (z, y) in self.0.iter_mut().zip(&light.leak) {
            *z = *z * (1. - law.leak).sqrt() - *y * law.leak.sqrt();
        }
        let keep = (1. - law.out).sqrt();
        let recover = (0.5 * law.out).sqrt();
        for parity in [usize::from(!law.reverse), usize::from(law.reverse)] {
            for i in (parity..S).step_by(2) {
                let j = (i + 1) % S;
                let a = (self.0[i] + self.0[j]) * 0.5;
                let d = ((self.0[i] - self.0[j]) * (0.5 * keep) + light.bonds[i] * recover)
                    .turn(law.link);
                self.0[i] = a + d;
                self.0[j] = a - d;
            }
        }
        for z in &mut self.0 {
            *z = z.turn(-law.constant - law.twist * z.power());
        }
    }
}
