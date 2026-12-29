//! Drum's two elastic characteristics, now pressed from either side.
//! The load has no memory of earlier deliveries.
use crate::{pipe::Plane, Result, Sum, C};
use std::f64::consts::PI;

#[derive(Clone, Debug)]
pub(crate) struct Face {
    pub depth: Vec<Plane>,
    pub mu: Vec<f64>,
    start: usize,
}
impl Face {
    pub fn new(n: usize, index: usize) -> Self {
        let m = n / 4;
        let side = if index == 0 { 1. } else { -1. };
        Self {
            depth: vec![Plane::default(); m],
            mu: (0..=m)
                .map(|j| side * (PI * (j as f64 / m as f64)).cos())
                .collect(),
            start: (4 + 8 * index) * n - n / 4,
        }
    }
    /// Local cell energies include their width h. Solve for the same
    /// normal velocity across the occupied depths at this site.
    pub fn turn(&mut self, skin: &mut Skin, n: usize) -> Result<Plane> {
        if self.depth.iter().all(Plane::dark) {
            return Ok(Plane::default());
        }
        for i in 0..n / 2 {
            let j = self.start + i;
            let a = skin.speed(j);
            let mut v = a;
            let impulse = |v: f64| {
                let mut p = 0.;
                for (cell, mu) in self.depth.iter().zip(self.mu.windows(2)) {
                    if !cell.dark() {
                        p += cell.0[i] * (mu[0] - mu[1]) / (C - mu[1] * v)
                    }
                }
                p * n as f64
            };
            let bound = impulse(0.).abs() / C;
            if !(bound <= 0.125 && a.abs() + C * bound < C / 2.) {
                return Err("skin outside resolved recoil sector");
            }
            let mut push = None;
            for _ in 0..32 {
                let q = impulse(v);
                let midpoint = a + 0.5 * q;
                if (midpoint - v).abs() <= 4. * f64::EPSILON * (1. + midpoint.abs()) {
                    push = Some(q);
                    v = midpoint;
                    break;
                }
                v = midpoint;
            }
            skin.add(j, push.ok_or("skin contact did not settle")?);
            for (cell, mu) in self.depth.iter_mut().zip(self.mu.windows(2)) {
                if !cell.dark() {
                    cell.0[i] *= (C - mu[0] * v) / (C - mu[1] * v)
                }
            }
        }
        self.depth.rotate_right(1);
        Ok(std::mem::take(&mut self.depth[0]))
    }
}

#[derive(Clone, Debug)]
pub struct Skin {
    right: Vec<f64>,
    left: Vec<f64>,
}
impl Skin {
    pub(crate) fn new(n: usize) -> Self {
        Self {
            right: vec![0.; 16 * n],
            left: vec![0.; 16 * n],
        }
    }
    pub fn speed(&self, i: usize) -> f64 {
        self.right[i] + self.left[i]
    }
    pub fn waves(&self) -> (&[f64], &[f64]) {
        (&self.right, &self.left)
    }
    pub(crate) fn add(&mut self, i: usize, j: f64) {
        self.right[i] += 0.5 * j;
        self.left[i] += 0.5 * j;
    }
    pub(crate) fn advance(&mut self) {
        self.right.rotate_right(1);
        self.left.rotate_left(1);
    }
    pub fn energy(&self) -> f64 {
        self.right
            .iter()
            .chain(&self.left)
            .map(|x| x * x)
            .collect::<Sum>()
            .get()
            * (16. / self.left.len() as f64)
    }
    pub fn momentum(&self) -> f64 {
        self.right
            .iter()
            .chain(&self.left)
            .copied()
            .collect::<Sum>()
            .get()
            * (16. / self.left.len() as f64)
    }
}
