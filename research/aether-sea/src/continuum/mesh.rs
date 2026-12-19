//! Periodic face fields. The backward divergence and forward gradient
//! are negative adjoints. No checkerboard mode is a pressure null mode.
use super::Pair;
use crate::Result;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesh {
    n: usize,
    h: f64,
}

/// Allowed in-plane velocities. Removing both kinds of distortion leaves
/// just the two uniform translations on this periodic mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Constraint {
    Free,
    Solenoidal,
    Potential,
    Both,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Flow {
    pub mean: Pair,
    pub rms: f64,
    pub divergence: f64,
    pub curl: f64,
}

impl Mesh {
    pub fn new(n: usize, spacing: f64) -> Result<Self> {
        if !(8..=128).contains(&n) || !n.is_power_of_two() || !(1e-4..=100.).contains(&spacing) {
            return Err("need a periodic square of side 8, 16, 32, 64 or 128");
        }
        Ok(Self { n, h: spacing })
    }
    pub fn side(self) -> usize {
        self.n
    }
    pub fn h(self) -> f64 {
        self.h
    }
    pub fn cells(self) -> usize {
        self.n * self.n
    }
    pub fn point(self, i: usize) -> Pair {
        let c = (self.n / 2) as f64;
        [
            ((i % self.n) as f64 - c) * self.h,
            ((i / self.n) as f64 - c) * self.h,
        ]
    }
    pub(super) fn plus(self, i: usize) -> [usize; 2] {
        [
            if (i + 1).is_multiple_of(self.n) {
                i + 1 - self.n
            } else {
                i + 1
            },
            (i + self.n) % self.cells(),
        ]
    }
    pub(super) fn minus(self, i: usize) -> [usize; 2] {
        [
            if i.is_multiple_of(self.n) {
                i + self.n - 1
            } else {
                i - 1
            },
            (i + self.cells() - self.n) % self.cells(),
        ]
    }
    pub(super) fn div(self, u: &[Pair], i: usize) -> f64 {
        let [l, b] = self.minus(i);
        ((u[i][0] - u[l][0]) + (u[i][1] - u[b][1])) / self.h
    }
    pub(super) fn rot(self, u: &[Pair], i: usize) -> f64 {
        let [r, t] = self.plus(i);
        ((u[r][1] - u[i][1]) - (u[t][0] - u[i][0])) / self.h
    }
    pub(super) fn grad(self, p: &[f64], i: usize) -> Pair {
        self.plus(i).map(|k| (p[k] - p[i]) / self.h)
    }
    /// Centred derivative for the odd current and magnetic forces.
    pub fn gradient(self, p: &[f64]) -> Result<Vec<Pair>> {
        if p.len() != self.cells() {
            return Err("wrong scalar field length");
        }
        Ok((0..self.cells())
            .map(|i| {
                let (a, b) = (self.plus(i), self.minus(i));
                std::array::from_fn(|j| (p[a[j]] - p[b[j]]) / (2. * self.h))
            })
            .collect())
    }
    pub fn measure(self, v: &[Pair]) -> Result<Flow> {
        self.check(v)?;
        let mut b = Flow::default();
        for (i, &[x, y]) in v.iter().enumerate() {
            b.mean[0] += x;
            b.mean[1] += y;
            b.rms += x * x + y * y;
            b.divergence += self.div(v, i).powi(2);
            b.curl += self.rot(v, i).powi(2);
        }
        let n = self.cells() as f64;
        b.mean = b.mean.map(|x| x / n);
        b.rms = (b.rms / n).sqrt();
        b.divergence = (b.divergence / n).sqrt();
        b.curl = (b.curl / n).sqrt();
        Ok(b)
    }
    fn check(self, v: &[Pair]) -> Result {
        if v.len() != self.cells() || v.iter().flatten().any(|x| !x.is_finite()) {
            return Err("invalid face field");
        }
        Ok(())
    }
    /// Orthogonal projection. Return removed squared norm, with no mass,
    /// cell area or factor of 1/2 applied.
    pub fn project(self, v: &mut [Pair], constraint: Constraint) -> Result<f64> {
        self.check(v)?;
        if constraint == Constraint::Free {
            return Ok(0.);
        }
        let mean = self.measure(v)?.mean;
        let potential = if constraint == Constraint::Both {
            Vec::new()
        } else {
            let d = (0..v.len()).map(|i| self.div(v, i)).collect::<Vec<_>>();
            self.inverse(&d, [0.; 2])?
        };
        let mut removed = 0.;
        for (i, u) in v.iter_mut().enumerate() {
            let g = if potential.is_empty() {
                [0.; 2]
            } else {
                self.grad(&potential, i)
            };
            for a in 0..2 {
                let z = match constraint {
                    Constraint::Both => mean[a],
                    Constraint::Solenoidal => u[a] - g[a],
                    Constraint::Potential => mean[a] + g[a],
                    Constraint::Free => unreachable!(),
                };
                removed += (u[a] - z).powi(2);
                u[a] = z;
            }
        }
        Ok(removed)
    }

    /// Solve (Laplacian - (beta . D_centered)^2) p = source - mean.
    /// The constant component is specified separately by the experiment.
    pub fn inverse(self, source: &[f64], beta: Pair) -> Result<Vec<f64>> {
        if source.len() != self.cells()
            || source.iter().any(|x| !x.is_finite())
            || !(0.0..1.).contains(&beta[0].hypot(beta[1]))
        {
            return Err("invalid periodic inverse or supercritical boost");
        }
        let mut z = source.iter().map(|&x| [x, 0.]).collect::<Vec<_>>();
        let n = self.n;
        transform(&mut z, n, false);
        let mut symbol = Vec::with_capacity(n);
        for k in 0..n {
            let t = TAU * k as f64 / n as f64;
            symbol.push(((2. * (t / 2.).sin() / self.h).powi(2), t.sin() / self.h));
        }
        z[0] = [0.; 2];
        for (i, v) in z.iter_mut().enumerate().skip(1) {
            let (x, dx) = symbol[i % n];
            let (y, dy) = symbol[i / n];
            let den = (dx * beta[0] + dy * beta[1]).powi(2) - (x + y);
            v[0] /= den;
            v[1] /= den;
        }
        transform(&mut z, n, true);
        if z.iter().flatten().any(|x| !x.is_finite()) {
            return Err("periodic inverse overflow");
        }
        Ok(z.into_iter().map(|p| p[0]).collect())
    }
}

// In-place radix-two transform of a square, rows then columns. Components
// below are the real and imaginary parts of one complex number.
fn transform(z: &mut [Pair], n: usize, back: bool) {
    for _ in 0..2 {
        for v in z.chunks_exact_mut(n) {
            for i in 0..n {
                let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
                if i < j {
                    v.swap(i, j);
                }
            }
        }
        let mut k = 1;
        while k < n {
            for j in 0..k {
                let t = std::f64::consts::PI * j as f64 / k as f64;
                let (s, c) = (if back { t } else { -t }).sin_cos();
                for v in z.chunks_exact_mut(2 * k) {
                    let [a, b] = v[j];
                    let [x, y] = v[j + k];
                    let (u, w) = (c * x - s * y, c * y + s * x);
                    v[j] = [a + u, b + w];
                    v[j + k] = [a - u, b - w];
                }
            }
            k *= 2;
        }
        for i in 0..n {
            for j in 0..i {
                z.swap(i * n + j, j * n + i);
            }
        }
    }
    if back {
        for x in z.iter_mut().flatten() {
            *x /= (n * n) as f64;
        }
    }
}
