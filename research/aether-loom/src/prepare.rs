//! All stochastic operations stop at release. Thermal motion uses the
//! exact conditional law on a ring with both total momenta zero.
use crate::Line;
use std::f64::consts::TAU;
struct Draw {
    state: u64,
}
impl Draw {
    fn unit(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (((z ^ (z >> 31)) >> 12) as f64 + 0.5) / 4503599627370496.
    }
    fn centred<const N: usize>(&mut self, variance: f64) -> [f64; N] {
        let mut z = [0.; N];
        for pair in z.chunks_mut(2) {
            let r = (-2. * variance * self.unit().ln()).sqrt();
            let (sn, cs) = (TAU * self.unit()).sin_cos();
            pair[0] = r * cs;
            if pair.len() > 1 {
                pair[1] = r * sn;
            }
        }
        let mean = z.iter().sum::<f64>() / N as f64;
        z.map(|v| v - mean)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Along,
    Across,
}

impl<const N: usize> Line<N> {
    pub fn thermal(seed: u64, temp: f64) -> Self {
        assert!(((1. / 16_777_216.)..=16.).contains(&temp));
        let mut r = Draw {
            state: seed ^ 0x1440_a817_779e_6d07,
        };
        let mut w = Self::straight();
        let n = N as f64;
        // For S=sum y^2 the marginal Boltzmann factor contains
        // S/2 + S²/(8N). Complete the square about the proposal mean.
        let v = 2. * temp / (1. + (1. + 2. * temp * (n - 1.) / n).sqrt());
        let (y, avg) = loop {
            let y = r.centred::<N>(v);
            let s = y.iter().map(|z| z * z).sum::<f64>();
            if 8. * n * temp * r.unit().ln() <= -(s - (n - 1.) * v).powi(2) {
                break (y, 0.5 * s / n);
            }
        };
        let x = r.centred::<N>(temp);
        let a = r.centred::<N>(temp);
        let b = r.centred::<N>(temp);
        for (i, p) in w.0.iter_mut().enumerate() {
            p.x = x[i] + avg - 0.5 * y[i] * y[i];
            p.y = y[i];
            p.a = a[i];
            p.b = b[i];
        }
        w
    }
    /// Add an exact dose in a single zero-momentum velocity mode.
    /// No static deformation is installed. The signed direction labels
    /// the final projection of the velocity onto the two-point mode.
    pub fn pulse(&mut self, axis: Axis, at: usize, sign: i8, dose: f64) {
        assert!((sign == 1 || sign == -1) && dose.is_finite() && dose > 0. && at < N);
        let next = (at + 1) % N;
        let project = |j: usize| match axis {
            Axis::Along => self.0[j].a,
            Axis::Across => self.0[j].b,
        };
        let q = 0.5 * (project(at) - project(next));
        let boost = f64::from(sign) * (dose + q * q).sqrt() - q;
        match axis {
            Axis::Along => {
                self.0[at].a += boost;
                self.0[next].a -= boost;
            }
            Axis::Across => {
                self.0[at].b += boost;
                self.0[next].b -= boost;
            }
        }
    }
}
