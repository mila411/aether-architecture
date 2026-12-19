//! A retarded trapezoidal average on a finite arc. A ray of length k
//! uses the sample from exactly k * lag steps ago. Retaining the two
//! directed sums costs O(n) arithmetic per step after preparation.
//! A direct evaluation uses the same source rows with no recurrence.
use super::{Cell, Law, Result, VecDeque};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Moment {
    x: f64,
    y: f64,
    second: f64,
}
impl Moment {
    pub fn strength(self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn velocity(self, q: f64) -> f64 {
        2. * self.y - 16. * q * q * self.second
    }
}

// zeroth, cosine and sine of harmonics one and two in a ray's own direction
type Ray = [f64; 5];
type Pair = [Ray; 2];
fn basis(x: f64) -> Ray {
    [1., x.cos(), x.sin(), (2. * x).cos(), (2. * x).sin()]
}

fn offset(i: usize, k: usize, n: usize) -> [usize; 2] {
    [(i + k) % n, (i + n - k) % n]
}

#[derive(Clone)]
pub(super) struct Messages {
    law: Law,
    weights: Vec<Ray>,
    mean_cos: f64,
    pub history: VecDeque<Vec<f64>>,
    cache: VecDeque<Vec<Pair>>,
    next: Vec<Pair>,
    source: Vec<f64>,
    values: Vec<Moment>,
}

impl Messages {
    pub fn new(law: Law, history: VecDeque<Vec<f64>>) -> Result<Self> {
        let Law {
            cells: n,
            radius: r,
            lag,
            ..
        } = law;
        if history.len() != lag * r
            || history
                .iter()
                .any(|row| row.len() != n || row.iter().any(|v| !(0. ..=2e6).contains(v)))
        {
            return Err("incomplete or invalid in-flight history");
        }
        let weights: Vec<_> = (0..=r).map(|k| basis(k as f64 * law.dx())).collect();
        let mean_cos = (weights[1..r].iter().map(|b| b[1]).sum::<f64>()
            + 0.5 * (1. + weights[r][1]))
            / r as f64;
        let mut cache = VecDeque::new();
        // At restart the first old sum ends at t=-lag, then t=1-lag, ...
        // before the first current sample. No extrapolation into the past.
        for t in 0..lag {
            let mut block = vec![Pair::default(); n];
            for (k, b) in weights[..r].iter().enumerate() {
                let row = &history[t + (r - 1 - k) * lag];
                for (i, p) in block.iter_mut().enumerate() {
                    for (ray, j) in p.iter_mut().zip(offset(i, k, n)) {
                        for (v, w) in ray.iter_mut().zip(b) {
                            *v += (row[j] - 1.) * w;
                        }
                    }
                }
            }
            cache.push_back(block);
        }
        Ok(Self {
            law,
            weights,
            mean_cos,
            history,
            cache,
            next: vec![Pair::default(); n],
            source: vec![0.; n],
            values: vec![Moment::default(); n],
        })
    }

    fn literal(&mut self) {
        let Law {
            cells: n,
            radius: r,
            lag,
            ..
        } = self.law;
        for (i, out) in self.values.iter_mut().enumerate() {
            let mut z = Moment::default();
            // Subtracting a fixed unit background keeps exact uniformity
            // quiet. The cosine correction removes the arc's own resultant.
            for (k, b) in self.weights.iter().enumerate() {
                let row = if k == 0 || lag == 0 {
                    &self.source
                } else {
                    &self.history[(r - k) * lag]
                };
                let [j, l] = offset(i, k, n);
                let w = if k == 0 || k == r { 0.5 } else { 1. };
                z.x += w * ((row[j] - 1.) + (row[l] - 1.)) * (b[1] - self.mean_cos);
                z.y += w * (row[j] - row[l]) * b[2];
                z.second += w * (row[j] - row[l]) * b[4];
            }
            let a = 1. / (2 * r) as f64;
            *out = Moment {
                x: z.x * a,
                y: z.y * a,
                second: z.second * a,
            };
        }
    }

    // On the full circle with no delay, a single global projection suffices.
    fn instant(&mut self) {
        let n = self.law.cells;
        let mut z = [0.; 4];
        for (i, &e) in self.source.iter().enumerate() {
            let [_, c, s, u, v] = self.weights[i.min(n - i)];
            let d = if i > n / 2 { -1. } else { 1. };
            for (w, f) in z.iter_mut().zip([c, d * s, u, d * v]) {
                *w += f * (e - 1.) / n as f64;
            }
        }
        for (i, m) in self.values.iter_mut().enumerate() {
            let [_, c, s, u, v] = self.weights[i.min(n - i)];
            let d = if i > n / 2 { -1. } else { 1. };
            *m = Moment {
                x: z[0] * c + z[1] * s * d,
                y: z[1] * c - z[0] * s * d,
                second: z[3] * u - z[2] * v * d,
            };
        }
    }

    fn roll(&mut self) {
        let Law {
            cells: n,
            radius: r,
            ..
        } = self.law;
        let [_, c, s, u, v] = self.weights[1];
        let [_, cr, sr, ur, vr] = self.weights[r];
        let past = &self.history[0];
        let prev = &self.cache[0];
        let w = 1. / (2 * r) as f64;
        for (i, pair) in self.next.iter_mut().enumerate() {
            let here = self.source[i] - 1.;
            let [jp, jm] = offset(i, r, n);
            let edge = [past[jp] - 1., past[jm] - 1.];
            for (d, j) in offset(i, 1, n).into_iter().enumerate() {
                let [a, b, h, g, k] = prev[j][d];
                let last = edge[d];
                pair[d] = [
                    here + a - last,
                    here + c * b - s * h - cr * last,
                    s * b + c * h - sr * last,
                    here + u * g - v * k - ur * last,
                    v * g + u * k - vr * last,
                ];
            }
            // Two sums over k=0..r-1. Give the center one full weight
            // overall and each of the two endpoints half a weight.
            let [p, m] = *pair;
            let add = 0.5 * (edge[0] + edge[1]);
            let sub = 0.5 * (edge[0] - edge[1]);
            let total = p[0] + m[0] - here + add;
            self.values[i] = Moment {
                x: w * (p[1] + m[1] - here + cr * add - self.mean_cos * total),
                y: w * (p[2] - m[2] + sr * sub),
                second: w * (p[4] - m[4] + vr * sub),
            };
        }
    }

    pub fn receive(&mut self, cells: &[Cell], light: bool, direct: bool) -> &[Moment] {
        for (v, c) in self.source.iter_mut().zip(cells) {
            *v = if light { c.intensity() } else { c.density() };
        }
        if self.law.lag > 0 {
            self.roll();
            if direct {
                self.literal();
            }
        } else if direct || 2 * self.law.radius != self.law.cells {
            self.literal();
        } else {
            self.instant();
        }
        &self.values
    }

    pub fn commit(&mut self) {
        if self.law.lag > 0 {
            self.cache.rotate_left(1);
            self.history.rotate_left(1);
            std::mem::swap(self.cache.back_mut().unwrap(), &mut self.next);
            std::mem::swap(self.history.back_mut().unwrap(), &mut self.source);
        }
    }
}
