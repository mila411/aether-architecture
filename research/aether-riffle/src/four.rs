//! Exact finite laws at full occupancy. All probabilities up to eight
//! steps and the brightness moments fit in u128 with the common scale.

use crate::{Cell, Field, Mixer, FOUR};
use std::fmt;

pub const A: Field<4> = Field([Cell::PLUS, Cell::MINUS, Cell::PLUS, Cell::MINUS]);
pub const DARK: Field<4> = Field([Cell::DARK; 4]);
pub const SCALE: u128 = 12u128.pow(4);
pub const MAX_STEPS: usize = 8;

/// A reduced ratio. Data tables keep numerator and denominator separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ratio(pub u128, pub u128);
impl Ratio {
    pub fn new(num: u128, den: u128) -> Self {
        assert!(den > 0);
        let (mut a, mut b) = (num, den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Self(num / a, den / a)
    }
    pub fn value(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
}
impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.0, self.1)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Eye {
    /// Signed light at all sites.
    Frame,
    /// Total optical energy.
    Energy,
    /// Signed light at one site.
    Site,
    /// Squared light at one site.
    Intensity,
}

impl Eye {
    pub const ALL: [Self; 4] = [Self::Frame, Self::Energy, Self::Site, Self::Intensity];
    pub fn sees_same(self, s: Field<4>, other: Field<4>) -> bool {
        match self {
            Self::Frame => s.light() == other.light(),
            Self::Energy => s.energy()[0] == other.energy()[0],
            Self::Site => s.0[0].sum() == other.0[0].sum(),
            Self::Intensity => s.0[0].energy()[0] == other.0[0].energy()[0],
        }
    }
}

/// Each matrix row sums to SCALE, including every wait and repeated outcome.
pub struct Ring {
    states: Vec<Field<4>>,
    rows: Vec<Vec<(usize, u32)>>,
}

impl Default for Ring {
    fn default() -> Self {
        let mut states = vec![];
        for mut digits in 0..625 {
            let s = Field(std::array::from_fn(|_| {
                let v = digits % 5;
                digits /= 5;
                Cell::new(v as u8, 4 - v as u8).unwrap()
            }));
            if s.counts() == [8, 8] {
                states.push(s);
            }
        }
        states.sort_unstable();
        let mixer = Mixer::new(FOUR);
        let rows = states
            .iter()
            .map(|s| {
                let moves = mixer.scatter(*s);
                let n = moves.denominator;
                assert_eq!(SCALE as u32 % n, 0);
                moves
                    .rows
                    .into_iter()
                    .map(|(next, mass)| {
                        (
                            states.binary_search(&next).unwrap(),
                            mass * (SCALE as u32 / n),
                        )
                    })
                    .collect()
            })
            .collect();
        Self { states, rows }
    }
}

#[derive(Clone, Debug)]
pub struct Distribution {
    weights: Vec<u128>,
    scale: u128,
    age: usize,
}

impl Ring {
    pub fn states(&self) -> &[Field<4>] {
        &self.states
    }
    pub fn transitions(&self, from: usize) -> &[(usize, u32)] {
        &self.rows[from]
    }
    pub fn at(&self, s: Field<4>) -> Result<Distribution, &'static str> {
        let i = self
            .states
            .binary_search(&s)
            .map_err(|_| "need eight motions of each sign")?;
        let mut weights = vec![0; self.states.len()];
        weights[i] = 1;
        Ok(Distribution {
            weights,
            scale: 1,
            age: 0,
        })
    }

    /// Propagate the entire subprobability measure. Filtering removes
    /// paths only in the laboratory. It does not renormalize them.
    pub fn advance(
        &self,
        law: &mut Distribution,
        keep: impl Fn(Field<4>) -> bool,
    ) -> Result<(), &'static str> {
        if law.age >= MAX_STEPS {
            return Err("eight exact steps exhausted");
        }
        let mut next = vec![0; self.states.len()];
        for (i, &w) in law.weights.iter().enumerate() {
            if w == 0 {
                continue;
            }
            for &(k, m) in &self.rows[i] {
                next[k] += w * u128::from(m);
            }
        }
        for (&s, v) in self.states.iter().zip(&mut next) {
            if !keep(s) {
                *v = 0;
            }
        }
        law.weights = next;
        law.scale *= SCALE;
        law.age += 1;
        Ok(())
    }

    /// Fraction of paths that agree with every sample of the retained
    /// direction control, starting at the common dark frame.
    pub fn mimic(&self, eye: Eye, steps: usize) -> Result<Ratio, &'static str> {
        let mut law = self.at(DARK)?;
        for t in 1..=steps {
            let goal = if t % 2 == 1 { A } else { DARK };
            self.advance(&mut law, |s| eye.sees_same(s, goal))?;
        }
        Ok(law.total())
    }
    pub fn probability(&self, law: &Distribution, filter: impl Fn(Field<4>) -> bool) -> Ratio {
        let m = self
            .states
            .iter()
            .zip(&law.weights)
            .filter(|(s, _)| filter(**s))
            .map(|(_, w)| w)
            .sum();
        Ratio::new(m, law.scale)
    }
    /// Unconditional optical share. Filtered paths contribute zero.
    pub fn light_share(&self, law: &Distribution) -> Ratio {
        let n = self
            .states
            .iter()
            .zip(&law.weights)
            .map(|(s, w)| w * u128::from(s.energy()[0]))
            .sum();
        Ratio::new(n, law.scale * 64)
    }
}
impl Distribution {
    pub fn total(&self) -> Ratio {
        Ratio::new(self.weights.iter().sum(), self.scale)
    }
    pub fn weights(&self) -> &[u128] {
        &self.weights
    }
    pub fn denominator(&self) -> u128 {
        self.scale
    }
}

/// A control with persistent slots arriving at each site. A sign is
/// sent back along the very link it arrived on. The two stays remain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mirror([[i8; 4]; 4]);
impl Mirror {
    pub fn cold() -> Self {
        Self(std::array::from_fn(|i| {
            [if i % 2 == 0 { 1 } else { -1 }; 4]
        }))
    }
    pub fn step(self) -> Self {
        Self(std::array::from_fn(|i| {
            [
                self.0[(i + 3) % 4][3],
                self.0[i][1],
                self.0[i][2],
                self.0[(i + 1) % 4][0],
            ]
        }))
    }
    pub fn field(self) -> Field<4> {
        Field(self.0.map(|slots| {
            let n = slots.iter().filter(|&&s| s > 0).count() as u8;
            Cell::new(n, 4 - n).unwrap()
        }))
    }
}

/// m copies of each outgoing slot on each of n even sites. Energy is
/// fixed by rescaling each sign by 1/sqrt(m). Logarithms keep the
/// single-step return probability readable after f64 underflow.
#[derive(Clone, Copy, Debug)]
pub struct Refinement {
    pub log10_match: f64,
    pub log10_cycle: f64,
    pub first_share: f64,
    pub stationary_share: f64,
    pub uniform_bound: f64,
}
impl Refinement {
    pub fn new(n: usize, m: usize) -> Result<Self, &'static str> {
        if !(4..=128).contains(&n) || n % 2 != 0 || !(1..=4096).contains(&m) {
            return Err("use 4..128 even sites, 1..4096 copies");
        }
        let center = |h: usize| {
            (1..=h)
                .map(|i| ((h + i) as f64 / i as f64).log10())
                .sum::<f64>()
        };
        let first_share = 5. / (8. * (4 * m - 1) as f64);
        let c = (std::f64::consts::PI / n as f64).cos();
        Ok(Self {
            log10_match: -(n as f64) * center(2 * m),
            log10_cycle: center(2 * m * n),
            first_share,
            stationary_share: (n - 1) as f64 / (4 * m * n - 1) as f64,
            uniform_bound: (first_share / (1. - c.powi(4))).min(1.),
        })
    }
}
