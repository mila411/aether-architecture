//! Deterministic control. Unordered motions are counted again at every
//! site. Opposite pairs can separate only because the material is handed.
use std::fmt;

/// The site capacities in this model are unbounded in principle. The
/// implementation represents up to 65535 quanta per sign in the ring.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Pool {
    pub plus: [u16; 3],
    pub minus: [u16; 3],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hand {
    Right,
    Left,
    Still,
}

impl Pool {
    pub const RETURN: Self = Self {
        plus: [0, 1, 1],
        minus: [1, 0, 1],
    };
    pub const OTHER: Self = Self {
        plus: [1, 1, 0],
        minus: [0, 0, 2],
    };
    pub const DARK: Self = Self {
        plus: [1, 1, 0],
        minus: [1, 1, 0],
    };
    pub fn light(self) -> [i32; 3] {
        std::array::from_fn(|i| i32::from(self.plus[i]) - i32::from(self.minus[i]))
    }
    pub fn counts(self) -> [u32; 2] {
        [self.plus, self.minus].map(|v| v.into_iter().map(u32::from).sum())
    }
    /// The observable energy of a group with n equal masses is m²/(2n).
    pub fn optical(self) -> f64 {
        let mut total = 0.;
        for (i, m) in self.light().into_iter().enumerate() {
            let n = f64::from(self.plus[i]) + f64::from(self.minus[i]);
            if n > 0. {
                total += f64::from(m).powi(2) / (2. * n);
            }
        }
        total
    }
    pub fn inverted(self) -> Self {
        Self {
            plus: self.minus,
            minus: self.plus,
        }
    }
    pub fn background(mut self, pairs: u16) -> Result<Self, &'static str> {
        for e in self.plus.iter_mut().chain(&mut self.minus) {
            *e = e.checked_add(pairs).ok_or("background too large")?;
        }
        Ok(self)
    }
    pub fn step(self, hand: Hand) -> Result<Self, &'static str> {
        if self.counts().iter().any(|&n| n > u32::from(u16::MAX)) {
            return Err("ring capacity exceeded");
        }
        let mut out = Self {
            plus: [0; 3],
            minus: [0; 3],
        };
        for i in 0..3 {
            let a = self.plus[i];
            let b = self.minus[i];
            let both = a.min(b);
            let l = (i + 2) % 3;
            let r = (i + 1) % 3;
            let (to_plus, to_minus) = match hand {
                Hand::Right => (r, l),
                Hand::Left => (l, r),
                Hand::Still => (i, i),
            };
            out.plus[to_plus] += both;
            out.minus[to_minus] += both;
            for (field, count) in [(&mut out.plus, a - both), (&mut out.minus, b - both)] {
                field[l] += count / 2;
                field[r] += count / 2;
                field[i] += count % 2;
            }
        }
        Ok(out)
    }
    /// A simultaneous irreversible load on each edge (-,+). The two signs
    /// must each be alone, so adjacent bindings cannot share a site.
    pub fn bind(self) -> (Self, [bool; 3]) {
        let mut out = self;
        let bound = std::array::from_fn(|i| {
            let j = (i + 1) % 3;
            if (self.plus[i], self.minus[i], self.plus[j], self.minus[j]) == (0, 1, 1, 0) {
                out.minus[i] = 0;
                out.plus[j] = 0;
                true
            } else {
                false
            }
        });
        (out, bound)
    }
}

impl fmt::Display for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}/{}/{}/{}/{}/{}",
            self.plus[0], self.plus[1], self.plus[2], self.minus[0], self.minus[1], self.minus[2]
        )
    }
}

/// Enumerate a small entire shell without constructing histories in the law.
/// Weights count independent placements of each labelled sign before it
/// loses its label. A uniform count-state prior is another experiment.
pub fn predecessors(target: Pool) -> Result<Vec<(Pool, u128)>, &'static str> {
    let [p, n] = target.counts();
    if p > 17 || n > 17 {
        return Err("at most 17 quanta per sign for exhaustive enumeration");
    }
    let ways = |m: u32| {
        let fact = |q: u32| (1..=u128::from(q)).product::<u128>();
        let mut v = vec![];
        for i in 0..=m {
            for j in 0..=m - i {
                let k = m - i - j;
                v.push((
                    [i as u16, j as u16, k as u16],
                    fact(m) / (fact(i) * fact(j) * fact(k)),
                ));
            }
        }
        v
    };
    let minus = ways(n);
    let mut all = vec![];
    for (a, w) in ways(p) {
        for &(b, v) in &minus {
            let s = Pool { plus: a, minus: b };
            if s.step(Hand::Right)? == target {
                all.push((s, w * v));
            }
        }
    }
    Ok(all)
}
