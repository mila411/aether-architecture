//! Preparations and comparisons. A seed is used only before release.
use crate::{energy, Cradle, State, A, C, U, V};

pub fn dot(x: &[f64], y: &[f64]) -> f64 {
    assert_eq!(x.len(), y.len());
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}
pub fn add(x: &mut [f64], y: &[f64], a: f64) {
    assert_eq!(x.len(), y.len());
    for (i, j) in x.iter_mut().zip(y) {
        *i += a * j;
    }
}
pub fn normalize(z: &mut [f64], e: f64) {
    assert!(e.is_finite() && e >= 0.);
    if e == 0. {
        z.fill(0.);
        return;
    }
    let c = (e / energy(z)).sqrt();
    assert!(c.is_finite());
    for x in z {
        *x *= c;
    }
}

pub struct Draw(u64);
impl Draw {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub(super) fn signed(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        ((x >> 12) as f64 + 0.5) / (1_u64 << 51) as f64 - 1.
    }
    pub fn fill(&mut self, z: &mut [f64]) {
        for t in z.chunks_mut(2) {
            loop {
                let x = self.signed();
                let y = self.signed();
                let r = x * x + y * y;
                if r > 0. && r < 1. {
                    let s = (-2. * r.ln() / r).sqrt();
                    t[0] = x * s;
                    if t.len() == 2 {
                        t[1] = y * s;
                    }
                    break;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Like,
    Opposite,
    Left,
    Right,
}
impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Like => "like",
            Self::Opposite => "opposite",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

impl Cradle {
    pub fn warm(&self, seed: u64, e: f64) -> State {
        let mut z = self.blank();
        Draw::new(seed).fill(&mut z.0);
        normalize(&mut z.0, e);
        z
    }
    pub fn cold_receivers(&self, x: &State) -> State {
        let mut z = x.clone();
        z.0[self.receivers()].fill(0.);
        normalize(&mut z.0, x.energy());
        z
    }
    pub fn launch(&self, src: Source) -> State {
        let mut v = self.blank();
        let c = std::f64::consts::FRAC_1_SQRT_2;
        let [l, r] = match src {
            Source::Like => [c, c],
            Source::Opposite => [c, -c],
            Source::Left => [1., 0.],
            Source::Right => [0., 1.],
        };
        v.0[2 * A + 1] = l;
        v.0[2 * C + 1] = r;
        v
    }
    /// Velocity boost along a unit mode. The bench can pay exactly
    /// dose by reading the pre-existing component. An unadjusted kick
    /// instead pays dose plus a cross term which can be negative.
    pub fn write(&self, x: &State, src: Source, dose: f64, exact: bool) -> State {
        let v = self.launch(src);
        let a = dot(x.values(), v.values());
        self.add_signal(x, &v, boost(a, dose, exact))
    }
    pub fn add_signal(&self, x: &State, signal: &State, amplitude: f64) -> State {
        assert_eq!(x.0.len(), self.size);
        let mut y = x.clone();
        add(&mut y.0, signal.values(), amplitude);
        y
    }
    /// Retain just the internal part of a unit signal. The lab can
    /// subtract the known component in a matched copy. A body cannot.
    pub fn buried(&self, src: Source, age: usize) -> State {
        let mut signal = self.launch(src);
        self.run(&mut signal, age);
        signal.0[..self.internal().start].fill(0.);
        signal
    }
}

pub fn boost(a: f64, dose: f64, exact: bool) -> f64 {
    assert!(dose.is_finite() && dose >= 0.);
    if dose == 0. {
        return 0.;
    }
    if exact {
        (a * a + 2. * dose).sqrt() - a
    } else {
        (2. * dose).sqrt()
    }
}

impl State {
    pub fn exchange(&self) -> Self {
        let mut z = self.clone();
        z.0.swap(2 * U, 2 * V);
        z.0.swap(2 * U + 1, 2 * V + 1);
        z
    }
    /// The normalized difference of the two spring and speed pairs.
    pub fn relative(&self) -> [f64; 2] {
        [
            self.spring(U) - self.spring(V),
            self.speed(U) - self.speed(V),
        ]
        .map(|v| v * std::f64::consts::FRAC_1_SQRT_2)
    }
    pub fn common(&self) -> [f64; 2] {
        [
            self.spring(U) + self.spring(V),
            self.speed(U) + self.speed(V),
        ]
        .map(|v| v * std::f64::consts::FRAC_1_SQRT_2)
    }
}
