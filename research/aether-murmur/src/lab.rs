//! Preparations and observations. Only `State` enters the evolution.
use crate::{energy, Chamber, State, A, B, C, HAND, LOAD, N, TIP};

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
pub fn max_error(a: &State, b: &State) -> f64 {
    assert_eq!(a.0.len(), b.0.len());
    a.0.iter()
        .zip(&b.0)
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

impl Chamber {
    pub fn pair(&self, a: i8, c: i8) -> State {
        assert!((-1..=1).contains(&a) && (-1..=1).contains(&c));
        let mut x = self.blank();
        x.0[2 * A + 1] = f64::from(a) * 20_f64.sqrt();
        x.0[2 * C + 1] = f64::from(c) * 20_f64.sqrt();
        x
    }
    pub fn unit(&self, index: usize) -> State {
        let mut x = self.blank();
        x.0[index] = 1.;
        x
    }
    /// Project a copy, and return the energy carried out by the bench.
    pub fn rest(&self, x: &mut State) -> f64 {
        assert_eq!(x.0.len(), self.size);
        let removed = energy(&x.0[self.visible()]);
        x.0[self.visible()].fill(0.);
        removed
    }
    pub fn heat(&self, x: &State) -> f64 {
        energy(&x.0[self.hidden()])
    }
    pub fn read(&self, x: &State) -> Reading {
        assert_eq!(x.0.len(), self.size);
        let (tip, speed) = if self.material.load.is_some() {
            (x.extension(LOAD), x.momentum(LOAD))
        } else {
            (0., 0.)
        };
        Reading {
            hand: x.extension(B),
            momentum: x.momentum(B),
            tip,
            speed,
        }
    }
    pub fn ledger(&self, x: &State) -> Ledger {
        let mut road = 0.;
        for i in (0..N).filter(|&i| i != B) {
            road += energy(&x.0[2 * i..2 * i + 2]);
        }
        let r = self.read(x);
        Ledger {
            road,
            hand: r.body(),
            load: r.probe(),
            banks: std::array::from_fn(|i| energy(&x.0[self.bank(i)])),
        }
    }
    pub fn run(&self, x: &mut State, ticks: usize) {
        for _ in 0..ticks {
            self.step(x);
        }
    }
    /// Follow both physical coordinates. A date or maximum is never a
    /// coordinate in the chamber. Tick zero is the initial observation.
    pub fn watch(&self, x: &mut State, ticks: usize) -> [Watch; 2] {
        let mut marks = [Watch::default(); 2];
        for t in 0..=ticks {
            if t > 0 {
                self.step(x);
            }
            let r = self.read(x);
            marks[0].update(t, r.hand, r.momentum);
            marks[1].update(t, r.tip, r.speed);
        }
        marks
    }
}

/// Energy paid on each side of a cut. Each branch meets the visible
/// apparatus in exactly one place.
#[derive(Clone, Copy, Debug)]
pub struct Ledger {
    pub hand: f64,
    pub load: f64,
    pub road: f64,
    pub banks: [f64; N],
}
impl Ledger {
    pub fn visible(self) -> f64 {
        self.hand + self.load + self.road
    }
    pub fn total(self) -> f64 {
        self.visible() + self.banks.iter().sum::<f64>()
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub hand: f64,
    pub momentum: f64,
    pub tip: f64,
    pub speed: f64,
}
impl Reading {
    pub fn body(self) -> f64 {
        0.5 * (self.hand * self.hand + self.momentum * self.momentum)
    }
    pub fn probe(self) -> f64 {
        0.5 * (self.tip * self.tip + self.speed * self.speed)
    }
    pub fn samples(self) -> [f64; 4] {
        [self.hand, self.momentum, self.tip, self.speed]
    }
}
pub fn sign(v: f64, level: f64) -> i8 {
    i8::from(v >= level) - i8::from(v <= -level)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Watch {
    pub peak: f64,
    pub when: usize,
    pub first: Option<(usize, i8)>,
    pub quiet: Option<usize>,
    pub again: Option<usize>,
}
impl Watch {
    /// A quiet mark tests both normalized coordinates of this pair.
    /// An actual return must have the first sign. The laboratory can
    /// remember these three dates even when the body cannot.
    pub fn update(&mut self, t: usize, x: f64, p: f64) {
        if x.abs() > self.peak.abs() {
            self.peak = x;
            self.when = t;
        }
        let s = sign(x, 1.);
        if let Some((_, first)) = self.first {
            if self.quiet.is_none() && x * x + p * p <= 0.01 {
                self.quiet = Some(t);
            }
            if self.quiet.is_some() && s == first {
                self.again.get_or_insert(t);
            }
        } else if s != 0 {
            self.first = Some((t, s));
        }
    }
}

/// Laboratory sampling only. SplitMix64 and the Marsaglia polar transform.
/// No seed or generator is stored in a state. Trials can be replayed
/// independently without consuming all earlier trials.
pub struct Draw(u64);
impl Draw {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        ((x >> 12) as f64 + 0.5) * (1. / (1_u64 << 51) as f64) - 1.
    }
    pub fn normals(&mut self, z: &mut [f64]) {
        for part in z.chunks_mut(2) {
            loop {
                let a = self.uniform();
                let b = self.uniform();
                let d = a * a + b * b;
                if d > 0. && d < 1. {
                    let f = (-2. * d.ln() / d).sqrt();
                    part[0] = a * f;
                    if part.len() == 2 {
                        part[1] = b * f;
                    }
                    break;
                }
            }
        }
    }
    pub fn shell(&mut self, z: &mut [f64], e: f64) {
        self.normals(z);
        scale(z, e);
    }
}

pub fn scale(z: &mut [f64], e: f64) {
    assert!(e.is_finite() && e >= 0.);
    let w = energy(z);
    if e == 0. {
        z.fill(0.);
    } else {
        assert!(w > 0. && w.is_finite());
        let f = (e / w).sqrt();
        for a in z {
            *a *= f;
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Blank {
    /// All springs and masses on the fixed-energy sphere.
    Whole,
    /// The same sphere conditional on both instruments being at rest.
    Seated,
    /// The visible coordinates are all zero. Only the branches move.
    Bath,
}
impl Chamber {
    pub fn sample(&self, kind: Blank, seed: u64, e: f64) -> State {
        let mut x = self.blank();
        let mut draw = Draw::new(seed);
        match kind {
            Blank::Whole => draw.shell(&mut x.0, e),
            Blank::Seated => {
                draw.normals(&mut x.0);
                x.0[HAND..HAND + 2].fill(0.);
                if self.material.load.is_some() {
                    x.0[TIP..TIP + 2].fill(0.);
                }
                scale(&mut x.0, e);
            }
            Blank::Bath => draw.shell(&mut x.0[self.hidden()], e),
        }
        x
    }
}
