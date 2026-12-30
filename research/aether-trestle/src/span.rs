//! Lossless delay in a material coordinate. Each cell carries two
//! travelling components. Send and arrival always use distinct times.
use aether_felt::Span;
use aether_harp::{Result, Sum};

#[derive(Clone, Debug)]
pub(crate) struct Beam {
    cells: Vec<[f64; 2]>,
    head: usize,
    pub unit: f64,
}
impl Beam {
    pub fn new(span: Span, rate: usize, drift: f64) -> Result<Self> {
        if !(1..=512).contains(&span.units) || !(0.125..=256.).contains(&span.z) {
            return Err("invalid length or impedance");
        }
        Ok(Self {
            cells: vec![[drift * 0.5; 2]; span.cells(rate)],
            head: 0,
            unit: span.z / rate as f64,
        })
    }
    pub fn prepare(&mut self, gap: usize, count: usize, v: f64) -> Result<()> {
        if count == 0
            || gap.saturating_add(count) > self.cells.len()
            || !(0. ..=1.).contains(&v.abs())
        {
            return Err("invalid packet");
        }
        for a in &mut self.cells[gap..gap + count] {
            a[1] += v
        }
        Ok(())
    }
    /// Right-running first, then left-running, both about to arrive.
    pub fn incoming(&self) -> [f64; 2] {
        self.cells[self.head]
    }
    pub fn advance(&mut self, sent: [f64; 2]) {
        self.cells[self.head] = sent;
        self.head += 1;
        if self.head == self.cells.len() {
            self.head = 0
        }
    }
    pub fn mass(&self) -> f64 {
        self.unit * self.cells.len() as f64
    }
    pub fn totals(&self, u: f64) -> [f64; 2] {
        let (mut e, mut p) = (Sum::default(), Sum::default());
        for &[a, b] in &self.cells {
            e.add(self.unit * ((a - u / 2.).powi(2) + (b - u / 2.).powi(2)));
            p.add(self.unit * (a + b));
        }
        [e.get(), p.get()]
    }
    pub fn extend_hull(&self, range: &mut [f64; 2]) {
        for &v in self.cells.iter().flatten() {
            range[0] = range[0].min(2. * v);
            range[1] = range[1].max(2. * v);
        }
    }
    pub fn forward_peak(&self, u: f64) -> f64 {
        self.cells
            .iter()
            .map(|r| (r[0] - 0.5 * u).abs())
            .fold(0., f64::max)
    }
}
