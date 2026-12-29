//! Two travelling velocity components per cell, in opposing directions.
//! All three spans transmit at unit speed. Lengths use sixteenths.
use aether_harp::{Result, Sum};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub units: usize,
    pub z: f64,
}
impl Span {
    pub const fn new(units: usize, z: f64) -> Self {
        Self { units, z }
    }
    pub fn cells(self, rate: usize) -> usize {
        (rate / 16) * self.units
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Thread {
    rail: Vec<[f64; 2]>,
    head: usize,
    cell_mass: f64,
}
impl Thread {
    pub fn new(span: Span, rate: usize) -> Result<Self> {
        if !(1..=512).contains(&span.units) || !(0.125..=256.).contains(&span.z) {
            return Err("invalid span");
        }
        Ok(Self {
            rail: vec![[0.; 2]; span.cells(rate)],
            head: 0,
            cell_mass: span.z / rate as f64,
        })
    }
    pub fn mass(&self) -> f64 {
        self.cell_mass
    }
    pub fn ends(&self) -> [f64; 2] {
        self.rail[self.head]
    }
    pub fn advance(&mut self, pair: [f64; 2]) {
        self.rail[self.head] = pair;
        self.head += 1;
        if self.head == self.rail.len() {
            self.head = 0
        }
    }
    /// An initial packet on the rail facing the shoe. The first slot
    /// will reach the shoe on the next step. No later source is used.
    pub fn prepare(&mut self, skip: usize, count: usize, speed: f64) -> Result<()> {
        let n = skip.checked_add(count).ok_or("packet overflow")?;
        if n > self.rail.len() || count == 0 || !(0. ..=1.).contains(&speed.abs()) {
            return Err("invalid packet");
        }
        for r in &mut self.rail[skip..n] {
            r[1] = speed;
        }
        Ok(())
    }
    pub fn cell(&self, k: usize) -> [f64; 2] {
        let n = self.rail.len();
        assert!(k < n);
        [
            self.rail[(self.head + n - 1 - k) % n][0],
            self.rail[(self.head + k) % n][1],
        ]
    }
    pub fn totals(&self) -> [f64; 2] {
        let (mut e, mut p) = (Sum::default(), Sum::default());
        for &[v, w] in &self.rail {
            e.add(self.cell_mass * (v * v + w * w));
            p.add(self.cell_mass * (v + w));
        }
        [e.get(), p.get()]
    }
    pub fn difference(&self, other: &Self) -> f64 {
        (0..self.rail.len())
            .map(|i| {
                let [x, y] = self.cell(i);
                let [u, v] = other.cell(i);
                self.cell_mass * ((x - u).powi(2) + (y - v).powi(2))
            })
            .collect::<Sum>()
            .get()
    }
    pub fn empty(&self) -> bool {
        self.rail.iter().all(|r| *r == [0.; 2])
    }
}

/// Equal velocity and balanced transverse force at a massless join.
pub fn junction([l, r]: [f64; 2], [a, b]: [f64; 2]) -> [f64; 2] {
    if l == r {
        return [b, a];
    }
    let v = 2. * (l * a + r * b) / (l + r);
    [v - a, v - b]
}
