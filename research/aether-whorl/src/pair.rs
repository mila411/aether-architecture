use std::ops::{Add, Mul, Sub};

/// Two transverse components, or two scalar records in named port order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair(pub f64, pub f64);
impl Pair {
    pub const ZERO: Self = Self(0., 0.);
    pub fn axis(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self(c, s)
    }
    pub fn turn(self) -> Self {
        Self(-self.1, self.0)
    }
    pub fn rotate(self, angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        self * c + self.turn() * s
    }
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn area(self, b: Self) -> f64 {
        self.turn().dot(b)
    }
    pub fn norm2(self) -> f64 {
        self.dot(self)
    }
    pub fn sum(self) -> f64 {
        self.0 + self.1
    }
    pub fn squared(self) -> Self {
        Self(self.0 * self.0, self.1 * self.1)
    }
    pub fn mix(self) -> Self {
        Self(self.0 + self.1, self.0 - self.1) * std::f64::consts::FRAC_1_SQRT_2
    }
    pub fn finite(self) -> bool {
        self.0.is_finite() && self.1.is_finite()
    }
}
impl Add for Pair {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}
impl Sub for Pair {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}
impl Mul<f64> for Pair {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self(self.0 * s, self.1 * s)
    }
}
