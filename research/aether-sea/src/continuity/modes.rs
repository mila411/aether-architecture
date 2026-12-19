//! Positive Fourier moments Z_m = ∫ exp(i m φ) ρ(φ) dφ/(2π).
use super::Passage;
use crate::Result;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Mode(pub f64, pub f64);

impl Mode {
    pub fn turn(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self(c, s)
    }
    pub fn conj(self) -> Self {
        Self(self.0, -self.1)
    }
    pub fn abs(self) -> f64 {
        self.norm().sqrt()
    }
    pub fn norm(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
    pub fn angle(self) -> f64 {
        self.1.atan2(self.0)
    }
}

impl Add for Mode {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Mode {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul for Mode {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}
impl Mul<f64> for Mode {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        Self(self.0 * b, self.1 * b)
    }
}

pub(super) const MAX: usize = 64;

// Fixed storage for the basis, with zero extension at the high end.
// Neither a storage slot nor its index denotes a material constituent.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spectrum {
    pub z: [Mode; MAX + 3],
    pub order: usize,
}

impl Spectrum {
    pub fn empty(order: usize) -> Result<Self> {
        if !(2..=MAX).contains(&order) {
            return Err("use between 2 and 64 harmonics");
        }
        Ok(Self {
            z: [Mode::default(); MAX + 3],
            order,
        })
    }

    pub fn active(&self) -> &[Mode] {
        &self.z[..=self.order]
    }

    pub fn validate(&self) -> Result {
        if self.z[0] != Mode(1., 0.) || !self.active().iter().all(|z| z.norm() <= 1. + 1e-10) {
            return Err("non-physical moments");
        }
        Ok(())
    }

    pub fn at(&self, phase: f64) -> f64 {
        // Horner evaluation. Phase samples are not used in a solver step.
        let rot = Mode::turn(-phase);
        let mut x = Mode::default();
        for &z in self.active()[1..].iter().rev() {
            x = (x + z) * rot;
        }
        self.z[0].0 + 2. * x.0
    }

    pub fn derivative(&self, phase: f64) -> f64 {
        let rot = Mode::turn(-phase);
        let mut x = Mode::default();
        for m in (1..=self.order).rev() {
            x = (x + self.z[m] * m as f64) * rot;
        }
        2. * x.1
    }

    pub fn add(&self, delta: &Self, scale: f64) -> Self {
        let mut out = self.clone();
        for m in 1..=self.order {
            out.z[m] = self.z[m] + delta.z[m] * scale;
        }
        out
    }

    pub fn finish(&self, stages: [&Self; 4], flow: Passage) -> Self {
        let [a, b, c, d] = stages;
        let unit = Mode::turn(flow.angle);
        let mut rot = unit;
        let mut out = self.clone();
        for m in 1..=self.order {
            let slope = a.z[m] + (b.z[m] + c.z[m]) * 2. + d.z[m];
            out.z[m] = (self.z[m] + slope * (flow.dt / 6.)) * rot;
            rot = rot * unit;
        }
        out
    }
}
