//! Piecewise uniform string in velocity characteristics.
//! A cell has length c h and mass Z h. No cached wave energy or path log.
use aether_harp::{Result, Sum};

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub length: f64,
    pub density: f64,
    pub tension: f64,
}
impl Span {
    pub fn new(length: f64, impedance: f64, speed: f64) -> Self {
        Self {
            length,
            density: impedance / speed,
            tension: impedance * speed,
        }
    }
    pub fn impedance(self) -> f64 {
        (self.density * self.tension).sqrt()
    }
    pub fn speed(self) -> f64 {
        (self.tension / self.density).sqrt()
    }
    pub fn cells(self, rate: usize) -> Result<usize> {
        if !(self.length > 0.
            && self.density > 0.
            && self.tension > 0.
            && (0.125..=256.).contains(&self.impedance())
            && (0.125..=8.).contains(&self.speed()))
        {
            return Err("invalid elastic span");
        }
        let count = self.length * rate as f64 / self.speed();
        if !(1.0..=65536.).contains(&count) || (count - count.round()).abs() > 1e-9 {
            return Err("each transit must take a positive integral number of steps");
        }
        Ok(count.round() as usize)
    }
}

/// Each output is directed back into the corresponding input span.
pub fn junction(z: [f64; 2], a: [f64; 2]) -> [f64; 2] {
    // Preserve a truly uniform line including an exactly empty return.
    if z[0] == z[1] {
        return [a[1], a[0]];
    }
    let v = 2. * (z[0] * a[0] + z[1] * a[1]) / (z[0] + z[1]);
    [v - a[0], v - a[1]]
}

#[derive(Clone, Debug)]
struct Rails {
    cells: Vec<[f64; 2]>,
    head: usize,
}
impl Rails {
    fn new(count: usize) -> Self {
        Self {
            cells: vec![[0.; 2]; count],
            head: 0,
        }
    }
    fn leaving(&self) -> [f64; 2] {
        self.cells[self.head]
    }
    fn advance(&mut self, entering: [f64; 2]) {
        self.cells[self.head] = entering;
        self.head += 1;
        if self.head == self.cells.len() {
            self.head = 0
        }
    }
    // The first rail runs to the right, the second to the left.
    fn cell(&self, index: usize) -> [f64; 2] {
        let n = self.cells.len();
        assert!(index < n);
        [
            self.cells[(self.head + n - 1 - index) % n][0],
            self.cells[(self.head + index) % n][1],
        ]
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Line {
    spans: [Rails; 2],
    z: [f64; 2],
    h: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Exchange {
    pub toward_join: [f64; 2],
    pub away: [f64; 2],
    pub delta: f64,
    pub impulse: f64,
    pub seam_error: f64,
    pub momentum_error: f64,
}
impl Line {
    pub fn new(spans: [Span; 2], rate: usize) -> Result<Self> {
        Ok(Self {
            spans: [
                Rails::new(spans[0].cells(rate)?),
                Rails::new(spans[1].cells(rate)?),
            ],
            z: spans.map(Span::impedance),
            h: 1. / rate as f64,
        })
    }
    pub fn ends(&self) -> [f64; 2] {
        [self.spans[0].leaving()[1], self.spans[1].leaving()[0]]
    }
    pub fn cell(&self, side: usize, index: usize) -> [f64; 2] {
        self.spans[side].cell(index)
    }
    pub fn energy_momentum(&self) -> [f64; 2] {
        let (mut e, mut p) = (Sum::default(), Sum::default());
        for (s, &z) in self.spans.iter().zip(&self.z) {
            for &[a, b] in &s.cells {
                e.add(self.h * z * (a * a + b * b));
                p.add(self.h * z * (a + b));
            }
        }
        [e.get(), p.get()]
    }
    pub fn scale(&mut self, ratio: f64) {
        for s in &mut self.spans {
            for pair in &mut s.cells {
                for x in pair {
                    *x *= ratio
                }
            }
        }
    }
    pub fn advance(&mut self, ends: [f64; 2]) -> Exchange {
        let mut r = Exchange::default();
        let depart = self.ends();
        let cross = [self.spans[0].leaving()[0], self.spans[1].leaving()[1]];
        let out = junction(self.z, cross);
        r.toward_join = cross;
        r.away = out;
        for i in 0..2 {
            let m = self.h * self.z[i];
            r.delta += m * (ends[i].powi(2) - depart[i].powi(2));
            r.impulse += m * (ends[i] - depart[i]);
            r.seam_error += m * (out[i].powi(2) - cross[i].powi(2));
            r.momentum_error += m * (out[i] - cross[i])
        }
        r.delta += r.seam_error;
        r.impulse += r.momentum_error;
        self.spans[0].advance([ends[0], out[0]]);
        self.spans[1].advance([out[1], ends[1]]);
        r
    }
}
