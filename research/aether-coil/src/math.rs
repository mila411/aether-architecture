//! Optical momentum, two inertial coordinates and compensated laboratory sums.
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector {
    pub x: f64,
    pub z: f64,
}
impl Vector {
    pub const X: Self = Self { x: 1., z: 0. };
    pub const Z: Self = Self { x: 0., z: 1. };
    pub fn dot(self, b: Self) -> f64 {
        self.x * b.x + self.z * b.z
    }
    pub fn squared(self) -> f64 {
        self.dot(self)
    }
    pub fn peak(self) -> f64 {
        self.x.abs().max(self.z.abs())
    }
}
impl Add for Vector {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            x: self.x + b.x,
            z: self.z + b.z,
        }
    }
}
impl AddAssign for Vector {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b
    }
}
impl Sub for Vector {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            x: self.x - b.x,
            z: self.z - b.z,
        }
    }
}
impl Neg for Vector {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            x: -self.x,
            z: -self.z,
        }
    }
}
impl Mul<f64> for Vector {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        Self {
            x: self.x * b,
            z: self.z * b,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sum(f64, f64);
impl Sum {
    pub fn add(&mut self, x: f64) {
        let y = self.0 + x;
        self.1 += if self.0.abs() >= x.abs() {
            (self.0 - y) + x
        } else {
            (x - y) + self.0
        };
        self.0 = y;
    }
    pub fn get(self) -> f64 {
        self.0 + self.1
    }
}
impl FromIterator<f64> for Sum {
    fn from_iter<I: IntoIterator<Item = f64>>(v: I) -> Self {
        let mut sum = Self::default();
        for x in v {
            sum.add(x)
        }
        sum
    }
}
