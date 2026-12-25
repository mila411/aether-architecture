//! A deliberately transparent elastic comparison. Unlike the counting
//! medium this one carries the two travelling characteristics. At birth
//! every velocity and every current is zero. A finite stock of signed
//! strain can imitate a fresh source for a prescribed *local* interval.
use crate::Result;
use std::f64::consts::TAU;

#[derive(Debug, Clone)]
pub struct StringField {
    signs: Vec<i8>,
}
impl StringField {
    pub fn new(signs: &[i8]) -> Result<Self> {
        if !(3..=4095).contains(&signs.len())
            || signs.len() & 1 == 0
            || !signs.iter().all(|&s| s == 1 || s == -1)
        {
            return Err("expected an odd number of 3..4095 signs");
        }
        Ok(Self {
            signs: signs.to_vec(),
        })
    }
    pub fn energy(&self) -> f64 {
        self.signs.len() as f64 / 8.
    }
    // A C1 bump with compact support, height 1 and integral zero.
    fn strain(&self, x: f64) -> f64 {
        let j = x.round();
        let r = TAU * (x - j);
        let site = (j as i64).rem_euclid(self.signs.len() as i64);
        f64::from(self.signs[site as usize]) * (r.cos() + (2. * r).cos()) / 2.
    }
    pub fn field(&self, x: f64, t: f64) -> Result<[f64; 2]> {
        if !x.is_finite() || !t.is_finite() || x.abs() + t.abs() > 1e6 {
            return Err("sample outside range");
        }
        let a = self.strain(x + t);
        let b = self.strain(x - t);
        Ok([(a + b) / 2., (a - b) / 2.])
    }
    pub fn light(&self, step: usize) -> i8 {
        let n = self.signs.len();
        let k = step % n;
        (self.signs[k] - self.signs[(n - k) % n]) / 2
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Echo {
    pub half_length: usize,
    pub steps: usize,
    pub histories: u128,
    pub supported: u128,
    pub denominator: u128,
}
impl Echo {
    /// Equal prior accuracy. On supported words the independent law
    /// assigns at most the closed probability. Stop at the first lap.
    pub fn new(m: usize, samples: usize, unsigned: bool) -> Result<Self> {
        if !(1..=40).contains(&m) || samples > 2 * m + 1 {
            return Err("echo audit budget");
        }
        let d = samples.saturating_sub(m).min(m) as u32;
        let (a, b) = if unsigned {
            (1u128, 2u128)
        } else {
            (3u128, 8u128)
        };
        Ok(Self {
            half_length: m,
            steps: samples,
            histories: 1u128 << (2 * m + 1),
            supported: a.pow(d),
            denominator: b.pow(d) * if samples > 2 * m { 2 } else { 1 },
        })
    }
    pub fn accuracy(&self) -> f64 {
        1. - 0.5 * (self.supported as f64 / self.denominator as f64)
    }
}
