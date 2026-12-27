//! One-way propagation. Every arrival leaves the queue exactly once.
use crate::{spacing, Result};

#[derive(Debug)]
pub struct Line<const N: usize> {
    cells: Vec<[f64; N]>,
    index: usize,
    h: f64,
}
pub fn power<const N: usize>(v: [f64; N]) -> f64 {
    v.into_iter().map(|a| a * a).sum()
}
impl<const N: usize> Line<N> {
    pub fn new(n: usize, length: f64) -> Result<Self> {
        let h = spacing(n)?;
        let count = length / h;
        if !((1.0..=8. / h).contains(&count) && count.fract() == 0.) {
            return Err("resolve the positive flight on this mesh");
        }
        Ok(Self {
            cells: vec![[0.; N]; count as usize],
            index: 0,
            h,
        })
    }
    pub fn arriving(&self) -> [f64; N] {
        self.cells[self.index]
    }
    pub fn send(&mut self, v: [f64; N]) {
        self.cells[self.index] = v;
        self.index = (self.index + 1) % self.cells.len();
    }
    pub fn energy(&self) -> f64 {
        self.h * self.cells.iter().copied().map(power).sum::<f64>()
    }
}
