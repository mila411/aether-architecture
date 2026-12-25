//! Directed integer enclosures for the three loads. The integrator,
//! floating point, and observational samples are absent from this module.
//! Bounds are for named installations only.
use crate::{drive::Route, Result};
use std::ops::{Add, Div, Mul, Sub};

pub const SCALE: i128 = 100_000_000_000_000;
const T: i128 = 24;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    pub low: i128,
    pub high: i128,
}
type I = Bound;
const fn fixed(x: i128) -> I {
    I { low: x, high: x }
}
const ZERO: I = fixed(0);
const ONE: I = fixed(SCALE);
const TWO: I = fixed(2 * SCALE);
const RATE: I = fixed(2 * SCALE / 5);
fn ceil(x: i128, d: i128) -> i128 {
    -(-x).div_euclid(d)
}
fn rational(a: i128, b: i128) -> I {
    let v = a.checked_mul(SCALE).unwrap();
    I {
        low: v.div_euclid(b),
        high: ceil(v, b),
    }
}
impl Add for I {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            low: self.low.checked_add(o.low).unwrap(),
            high: self.high.checked_add(o.high).unwrap(),
        }
    }
}
impl Sub for I {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self {
            low: self.low.checked_sub(o.high).unwrap(),
            high: self.high.checked_sub(o.low).unwrap(),
        }
    }
}
impl Mul for I {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let p = |a: i128, b: i128| a.checked_mul(b).unwrap();
        let (l, h) = if self.low >= 0 && o.low >= 0 {
            (p(self.low, o.low), p(self.high, o.high))
        } else {
            let v = [
                p(self.low, o.low),
                p(self.low, o.high),
                p(self.high, o.low),
                p(self.high, o.high),
            ];
            (*v.iter().min().unwrap(), *v.iter().max().unwrap())
        };
        Self {
            low: l.div_euclid(SCALE),
            high: ceil(h, SCALE),
        }
    }
}
impl Div for I {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        assert!(o.low > 0);
        let l = self.low.checked_mul(SCALE).unwrap();
        let h = self.high.checked_mul(SCALE).unwrap();
        Self {
            low: l.div_euclid(if l >= 0 { o.high } else { o.low }),
            high: ceil(h, if h >= 0 { o.low } else { o.high }),
        }
    }
}
impl I {
    fn hull(self, y: Self) -> Self {
        Self {
            low: self.low.min(y.low),
            high: self.high.max(y.high),
        }
    }
    fn scaled(self, n: i128) -> Self {
        assert!(n >= 0);
        Self {
            low: self.low.checked_mul(n).unwrap(),
            high: self.high.checked_mul(n).unwrap(),
        }
    }
    fn over(self, n: i128) -> Self {
        assert!(n > 0);
        Self {
            low: self.low.div_euclid(n),
            high: ceil(self.high, n),
        }
    }
    fn square(self) -> Self {
        let mut s = self * self;
        s.low = s.low.max(0);
        s
    }
    fn root(self) -> Self {
        let lo = self.low.checked_mul(SCALE).unwrap().isqrt();
        let max = self.high.checked_mul(SCALE).unwrap();
        let hi = max.isqrt();
        Self {
            low: lo,
            high: hi + i128::from(hi * hi < max),
        }
    }
    fn exponential(x: i128) -> Self {
        assert!((0..=48 * SCALE).contains(&x));
        // Alternating bounds on exp(-x/64), then six outward squarings.
        let arg = fixed(x).over(64);
        let (mut term, mut value) = (ONE, ONE);
        for n in 1..=15 {
            term = (term * arg).over(n);
            value = if n % 2 == 0 {
                value + term
            } else {
                value - term
            };
        }
        value = value.hull(value + (term * arg).over(16));
        for _ in 0..6 {
            value = value.square()
        }
        value
    }
    fn decay(self) -> Self {
        if self.low == self.high {
            return Self::exponential(self.low);
        }
        Self {
            low: Self::exponential(self.high).low,
            high: Self::exponential(self.low).high,
        }
    }
    fn tail(self, b: Self) -> Self {
        Self {
            low: self.low,
            high: self.high.checked_add(b.high).unwrap(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Nominal,
    Box,
    Meter,
    Positive,
    Negative,
    Neutral,
}
#[derive(Debug, Clone, Copy)]
pub struct Certificate {
    pub a_at_four: Bound,
    pub travel: [Bound; 3],
    pub no_return: Bound,
}
struct Setting {
    lag: I,
    drag: I,
    storage: I,
    share: I,
    overlap: I,
}
impl Region {
    fn setting(self) -> Setting {
        let between = |lo, hi| rational(lo, 10000).hull(rational(hi, 10000));
        match self {
            Self::Nominal => Setting {
                lag: fixed(4 * SCALE),
                drag: rational(3, 20),
                storage: rational(3, 4),
                share: rational(41, 100),
                overlap: rational(9, 10),
            },
            Self::Meter => Setting {
                drag: rational(3, 10),
                ..Self::Nominal.setting()
            },
            Self::Neutral => Setting {
                lag: fixed(7 * SCALE),
                drag: rational(35, 1000),
                share: rational(33, 100),
                overlap: ZERO,
                storage: rational(3, 4),
            },
            Self::Positive | Self::Negative => Setting {
                lag: between(69900, 70100),
                drag: between(349, 351),
                storage: between(7490, 7510),
                share: between(3290, 3310),
                overlap: if self == Self::Positive {
                    between(8990, 9010)
                } else {
                    between(-9010, -8990)
                },
            },
            Self::Box => Setting {
                lag: between(40000, 40050),
                drag: between(1495, 1505),
                storage: between(7490, 7510),
                share: between(4090, 4110),
                overlap: between(8990, 9010),
            },
        }
    }
}
fn first(t: I, e: I) -> I {
    let p = (t.square() * e).square().scaled(2);
    p.scaled(2) / (ONE + (ONE + p.scaled(4)).root())
}
fn direct_and_filtered(t: I) -> [I; 2] {
    let a = t + rational(1, 2);
    let factor = (RATE * a).decay().over(5);
    let amp = a.square();
    let memory = (RATE * (amp * a - rational(1, 8))).over(3);
    [amp * factor, (memory.scaled(2) - amp) * factor]
}
fn distortion(i: I, drag: I) -> (I, I) {
    let z = i.scaled(2) / drag;
    let g = (z - ONE + ((z + ONE).square() + z.scaled(4)).root()).over(2);
    (g, ONE / (ONE + g))
}

struct Dose {
    total: I,
    at_four: I,
    late: [I; 2],
}

struct Panel {
    left: I,
    right: I,
    f: I,
    y: I,
    power: [I; 2],
}

fn source(n: i128, storage: I, mut visit: impl FnMut(Panel)) -> Dose {
    let dt = rational(1, n);
    let c = (RATE * dt).decay();
    let step = dt.decay();
    let inv = TWO.root() / TWO;
    let (mut x, mut previous, mut exp) = (ZERO, ZERO, ONE);
    let (mut a, mut a_at_four) = (ZERO, ZERO);
    for j in 0..n * T {
        let left = rational(j, n);
        let right = rational(j + 1, n);
        exp = exp * step;
        let next = first(right, exp);
        // Each panel lies in a monotone piece of v_A.
        let v = previous.hull(next);
        previous = next;
        a = a + v.over(n);
        if j + 1 == 4 * n {
            a_at_four = a
        }
        let f = v * inv;
        // Exact convolution of an input between its panel bounds.
        let new_x = c * x + (ONE - c) * f;
        let y = x.hull(new_x).scaled(2) - f;
        x = new_x;
        let power = [
            f.square(),
            (ONE - storage) * f.square() + storage * y.square(),
        ];
        visit(Panel {
            left,
            right,
            f,
            y,
            power,
        });
    }
    let tail = exp.square() * rational(2 * (T.pow(4) + 2 * T.pow(3) + 3 * T * T + 3 * T) + 3, 2);
    // The tail of H f includes the entire charge still in X.
    Dose {
        total: a.tail(tail),
        at_four: a_at_four,
        late: [tail.over(2), tail.over(2) + storage * x.square().scaled(5)],
    }
}

pub fn prove(region: Region, route: Route, units: u32) -> Result<Certificate> {
    if !matches!(
        route,
        Route::Shared | Route::Twins | Route::Pinned | Route::Matched
    ) || !matches!(units, 64 | 128 | 256 | 512 | 1024 | 2048 | 4096)
    {
        return Err("choose a supported route and proof resolution");
    }
    let Setting {
        lag,
        drag,
        storage,
        share,
        overlap,
    } = region.setting();
    let n = i128::from(units);
    let mut d = [lag; 2];
    let mut returns = [ZERO; 2];
    let mut crossed = [ZERO; 2];
    let dose = source(n, storage, |p| {
        let Panel {
            left,
            right,
            f,
            y,
            power,
        } = p;
        for i in 0..2 {
            let incident = if route == Route::Twins {
                power[i]
            } else {
                power[0] + power[1]
            };
            let (growth, k) = match route {
                Route::Pinned => (ZERO, ONE),
                _ => distortion(incident, drag),
            };
            let before = d[i];
            if route != Route::Matched {
                d[i] = d[i] + growth.over(n)
            }
            let arrival = (left + before).hull(right + d[i]);
            let [b, hb] = direct_and_filtered(arrival);
            let w = if i == 0 { ZERO } else { storage };
            let factor = if route == Route::Matched {
                k.root()
            } else {
                ONE
            };
            let cross = ((ONE - w) * f * b + w * y * hb) * factor;
            crossed[i] = crossed[i] + cross.over(n);
            returns[i] = returns[i] + (power[i] * k).over(n);
        }
    });
    let b_life = rational(2797, 640) * RATE.decay();
    let no_return = share * b_life;
    let weight = overlap.scaled(2) * (share * (ONE - share)).root();
    let mut travel = [dose.total, ZERO, ZERO];
    for i in 0..2 {
        let e = dose.late[i];
        let c_tail = (e * b_life).root().high;
        let correlation = crossed[i]
            + I {
                low: -c_tail,
                high: c_tail,
            };
        travel[i + 1] = no_return + (ONE - share) * returns[i].tail(e) - weight * correlation;
    }
    Ok(Certificate {
        a_at_four: dose.at_four,
        travel,
        no_return,
    })
}

/// A fixed common flight time with the very same energy removed from
/// each ray as on the moving road. All other parameters range over Box.
/// The lifetime integrals are an exponential times a cubic in the delay,
/// plus a constant. A uniform tail allowance is in the constant term.
pub struct Stationary {
    base: [Bound; 2],
    weight: Bound,
    moments: [[Bound; 4]; 2],
}

pub fn stationary() -> Stationary {
    let Setting {
        storage,
        share,
        overlap,
        drag,
        ..
    } = Region::Box.setting();
    let n = 1024;
    let mut moments = [[ZERO; 4]; 2];
    let mut returns = [ZERO; 2];
    let dose = source(n, storage, |p| {
        let Panel {
            left,
            right,
            f,
            y,
            power,
        } = p;
        let (_, k) = distortion(power[0] + power[1], drag);
        // Remove exp(−0.4d) from b(u+d) and Hb(u+d). Collect
        // coefficients in ascending powers of d, with z = u + 1/2.
        let z = left.hull(right) + rational(1, 2);
        let direct = [z.square(), z.scaled(2), ONE, ZERO];
        let memory = [
            (z.square() * z - rational(1, 8)) * rational(4, 15),
            z.square() * rational(4, 5),
            z * rational(4, 5),
            rational(4, 15),
        ];
        let gain = k.root() * (RATE * z).decay().over(5);
        for i in 0..2 {
            let w = if i == 0 { ZERO } else { storage };
            returns[i] = returns[i] + (power[i] * k).over(n);
            for j in 0..4 {
                let dot = (ONE - w) * f * direct[j] + w * y * (memory[j] - direct[j]);
                moments[i][j] = moments[i][j] + (gain * dot).over(n);
            }
        }
    });
    let lamp = rational(2797, 640) * RATE.decay();
    let weight = overlap.scaled(2) * (share * (ONE - share)).root();
    let base = std::array::from_fn(|i| {
        let bound = (dose.late[i] * lamp).root().high;
        share * lamp
            + (ONE - share) * returns[i].tail(dose.late[i])
            + weight
                * I {
                    low: -bound,
                    high: bound,
                }
    });
    Stationary {
        base,
        weight,
        moments,
    }
}

impl Stationary {
    fn at(&self, d: I) -> [Bound; 2] {
        let mult = self.weight * (RATE * d).decay();
        std::array::from_fn(|i| {
            let [a, b, c, e] = self.moments[i];
            self.base[i] - mult * (a + d * (b + d * (c + d * e)))
        })
    }
    /// Return bounds for B and C at d = quarters / 4.
    pub fn at_quarters(&self, quarters: u32) -> Result<[Bound; 2]> {
        if quarters > 96 {
            return Err("sample through delay 24");
        }
        Ok(self.at(rational(quarters.into(), 4)))
    }
    /// All possible C travel for 0 <= d <= 11/2 and all possible B
    /// travel for d >= 11/2. Adjacent closed intervals cover the first
    /// range. On the second, b(u+d) decreases for every u >= 0 and
    /// sqrt(K) F is nonnegative. B increases to its unopposed term
    /// plus the power received in the reaction alone.
    pub fn exclusion(&self) -> (Bound, Bound) {
        let cut = rational(11, 2);
        let b = self.at(cut)[0].hull(self.base[0]);
        let c = (0..(11 * 256 / 2)).fold(self.at(ZERO)[1], |enclosure, i| {
            let d = rational(i, 256).hull(rational(i + 1, 256));
            enclosure.hull(self.at(d)[1])
        });
        (c, b)
    }
}
