//! The part of the third wave forced by one chord after a chosen fork.
//! A laboratory decomposition on the actual path. It is never an input
//! to the free law. Other chords still respond to the whole wave.
use crate::{coupling, flow::KICKS, Medium, Sea, Wave, FRAC_1_SQRT_2};
use aether_loom::Line;

#[derive(Clone, Copy, Debug)]
pub struct Part<const N: usize> {
    pub wave: [Wave; N],
    pub work: f64,
}
impl<const N: usize> Default for Part<N> {
    fn default() -> Self {
        Self {
            wave: [Wave::default(); N],
            work: 0.,
        }
    }
}
impl<const N: usize> Part<N> {
    pub fn energy(&self) -> f64 {
        self.projection(&self.wave) / 2.
    }
    pub fn projection(&self, w: &[Wave; N]) -> f64 {
        self.wave
            .iter()
            .zip(w)
            .map(|(a, b)| a.r * b.r + a.p * b.p)
            .sum()
    }
    /// An explicit intervention. Return the work, including interference.
    /// With -1 we remove the part. A reflection through the orthogonal
    /// hyperplane instead preserves the complete third energy.
    pub fn add_to(&self, w: &mut Sea<N>, amount: f64) -> f64 {
        let cost = amount * (self.projection(&w.wave) + amount * self.energy());
        for (a, b) in w.wave.iter_mut().zip(self.wave) {
            a.r += amount * b.r;
            a.p += amount * b.p;
        }
        cost
    }
    pub fn reflect(&self, w: &mut Sea<N>) -> f64 {
        let e = self.energy();
        assert!(e > 1e-16);
        self.add_to(w, -self.projection(&w.wave) / e)
    }
    /// Call once per drift from the inspection callback. The drift
    /// includes a source increment. Then propagate with zero other sources.
    pub fn drift(
        &mut self,
        m: Medium,
        stage: usize,
        from: &Line<N>,
        to: &Line<N>,
        source: Option<usize>,
    ) {
        if let Some(i) = source {
            let l = (i + N - 1) % N;
            let r = (i + 1) % N;
            let f = |q: &Line<N>| coupling(2. + q.0[l].x + q.0[i].x);
            let z = m.gain() * FRAC_1_SQRT_2 * (f(to) - f(from));
            self.work += z * (self.wave[l].p - self.wave[r].p + z);
            self.wave[l].p += z;
            self.wave[r].p -= z;
        }
        let h = m.speed() * m.dt() * KICKS[stage];
        if h == 0. {
            return;
        }
        let old = self.wave;
        for (i, q) in self.wave.iter_mut().enumerate() {
            q.r += 0.5 * h * (old[(i + 1) % N].p - q.p);
        }
        let mid = self.wave;
        for (i, q) in self.wave.iter_mut().enumerate() {
            q.p += h * (q.r - mid[(i + N - 1) % N].r);
        }
        let end = self.wave;
        for (i, q) in self.wave.iter_mut().enumerate() {
            q.r += 0.5 * h * (end[(i + 1) % N].p - q.p);
        }
    }
}
