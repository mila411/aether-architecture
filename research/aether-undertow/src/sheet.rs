//! Restart from an angular sheet. Each cell has a diagonal from its
//! bottom-left corner to its top-right corner. Motion is affine in each
//! triangle. The cold launch and elapsed time are absent from this state.

use crate::field::{crossings, sections};
use crate::{Profile, Reading};

#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    n: usize,
    values: Vec<f64>,
}

impl Sheet {
    /// At half a turn the characteristics run exactly along cell diagonals.
    pub fn capture(profile: &Profile) -> Self {
        let n = profile.knots().len();
        let mut samples = Vec::with_capacity(n * (n + 1));
        for j in 0..=n {
            for i in 0..n {
                samples.push(profile.at(i as f64 + (profile.half() + 0.5).floor() - j as f64));
            }
        }
        Self::from_samples(samples).unwrap()
    }

    pub fn from_samples(values: Vec<f64>) -> Result<Self, &'static str> {
        let n = values.len().isqrt();
        if !(2..=512).contains(&n)
            || values.len() != n * (n + 1)
            || !values.iter().all(|v| v.abs() <= 64.)
        {
            return Err("expected n+1 angular rows of n signed samples in [-64,64], 2 <= n <= 512");
        }
        Ok(Self { n, values })
    }

    fn offset(&self) -> f64 {
        (self.n % 2) as f64 / 2.
    }

    pub fn width(&self) -> usize {
        self.n
    }
    pub fn samples(&self) -> &[f64] {
        &self.values
    }

    /// Intervention. Repeat one angular column at all positions.
    pub fn repeat_column(&self, slot: usize) -> Self {
        assert!(slot < self.n);
        let mut out = self.clone();
        for row in out.values.chunks_exact_mut(self.n) {
            row.fill(row[slot]);
        }
        out
    }

    pub fn at(&self, x: f64, c: f64) -> f64 {
        assert!((-1. ..=1.).contains(&c) && x.is_finite());
        // With odd circumference the horizontal origin is half a cell later.
        let y = (x - self.offset()).rem_euclid(self.n as f64);
        let i = y.floor() as usize;
        let u = y - i as f64;
        let z = (c + 1.) * (self.n as f64 / 2.);
        let j = (z.floor() as usize).min(self.n - 1);
        let v = z - j as f64;
        let p = |a: usize, b: usize| self.values[b * self.n + (a % self.n)];
        let shared = p(i + 1, j + 1) * u.min(v) + p(i, j) * (1. - u.max(v));
        if u > v {
            shared + (u - v) * p(i + 1, j)
        } else {
            shared + (v - u) * p(i, j + 1)
        }
    }

    /// A negative flight is the direction-reversal control.
    pub fn fly(&self, x: f64, s: f64) -> Reading {
        let n = self.n as f64;
        let mut cuts = (0..=self.n)
            .map(|j| 2. * j as f64 / n - 1.)
            .collect::<Vec<_>>();
        crossings(&mut cuts, x - self.offset(), s);
        crossings(&mut cuts, x - self.offset() - n / 2., s + n / 2.);
        let mut r = Reading::default();
        sections(&mut cuts, |a, b| {
            r.add(a, b, self.at(x - a * s, a), self.at(x - b * s, b))
        });
        r
    }
}
