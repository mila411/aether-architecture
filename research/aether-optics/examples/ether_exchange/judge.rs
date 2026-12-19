//! A local, calibrated comparison. No names of emitters, device settings,
//! laboratory timing, coordinates, or access to the other observer.
use super::trace::LEN;
use super::Result;

pub const VARIATIONS: usize = 8;
pub const PER_CLASS: usize = 1 + 2 * VARIATIONS;

pub(super) fn inner<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
pub(super) fn difference<const N: usize>(a: &[f64; N], b: &[f64; N]) -> [f64; N] {
    std::array::from_fn(|k| a[k] - b[k])
}

pub(super) fn remove<const N: usize>(mut y: [f64; N], axes: &[[f64; N]]) -> [f64; N] {
    // Re-orthogonalise once because actuator changes can be nearly parallel.
    for _ in 0..2 {
        for v in axes {
            let scale = inner(&y, v);
            for (x, u) in y.iter_mut().zip(v) {
                *x -= scale * u;
            }
        }
    }
    y
}

pub(super) fn basis<const N: usize>(changes: impl Iterator<Item = [f64; N]>) -> Vec<[f64; N]> {
    let mut axes = Vec::new();
    for d in changes {
        let u = remove(d, &axes);
        let length = inner(&u, &u).sqrt();
        if length > 1e-12 * inner(&d, &d).sqrt() {
            axes.push(u.map(|x| x / length));
        }
    }
    axes
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub score: f64,
    /// Size of the unexplained part relative to the projected difference
    /// between the reference histories. Not a probability.
    pub mismatch: f64,
}

pub struct Judge<const N: usize = LEN> {
    pub(super) base: [f64; N],
    pub(super) history: [f64; N],
    pub(super) axes: Vec<[f64; N]>,
    signal2: f64,
    n: usize,
}

impl<const N: usize> Judge<N> {
    /// In each known reference history the first trace is the baseline.
    /// Subsequent pairs record small opposite changes of one actuator.
    pub fn new(cal: &[[f64; N]], variables: usize, n: usize) -> Result<Self> {
        if cal.len() != 2 * PER_CLASS || n > N || n <= variables || variables > VARIATIONS {
            return Err("invalid reference dimensions");
        }
        let window = |mut t: [f64; N]| {
            t[n..].fill(0.);
            t
        };
        let base = window(cal[0]);
        let contrast = window(difference(&cal[PER_CLASS], &base));
        let changes = (0..variables).map(|k| {
            let delta = |start: usize| difference(&cal[start + 2 * k + 2], &cal[start + 2 * k + 1]);
            let a = delta(0);
            let b = delta(PER_CLASS);
            window(std::array::from_fn(|i| a[i] + b[i]))
        });
        Self::fit(base, contrast, n, changes)
    }
    pub(super) fn fit(
        base: [f64; N],
        contrast: [f64; N],
        n: usize,
        changes: impl Iterator<Item = [f64; N]>,
    ) -> Result<Self> {
        let axes = basis(changes);
        let history = remove(contrast, &axes);
        let signal2 = inner(&history, &history);
        if !signal2.is_finite() || signal2 <= 1e-24 * inner(&contrast, &contrast) {
            return Err("references indistinguishable");
        }
        Ok(Self {
            base,
            history,
            axes,
            signal2,
            n,
        })
    }
    pub fn read(&self, film: &[f64; N]) -> Option<Reading> {
        if film[..self.n].iter().all(|&x| x == 0.) {
            return None;
        }
        let mut y = difference(film, &self.base);
        y[self.n..].fill(0.);
        let mut residual = remove(y, &self.axes);
        let score = inner(&residual, &self.history) / self.signal2;
        for (v, w) in residual.iter_mut().zip(self.history) {
            *v -= score * w;
        }
        let mismatch = (inner(&residual, &residual) / self.signal2).sqrt();
        (score.is_finite() && mismatch.is_finite()).then_some(Reading { score, mismatch })
    }
}
