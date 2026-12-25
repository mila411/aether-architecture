//! No external second flash is inserted during evolution. These are
//! continuous preparations indexed by a parameter x. Launch coordinates
//! are different, strictly increasing functions of x in the two histories.
//! Thereafter the same end is driven by each actual launch field.
use crate::{
    guide::{Ray, Slide},
    Result,
};
use std::f64::consts::PI;
pub const DELAY: f64 = 4.;
pub const END_DRAG: f64 = 2.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    One,
    Two,
    OneTwo,
    TwoOne,
}
impl History {
    pub const ALL: [Self; 4] = [Self::One, Self::Two, Self::OneTwo, Self::TwoOne];
    pub fn label(self) -> &'static str {
        match self {
            Self::One => "one",
            Self::Two => "two",
            Self::OneTwo => "one-two",
            Self::TwoOne => "two-one",
        }
    }
    pub fn energy(self) -> f64 {
        match self {
            Self::One => 2. * PI,
            Self::Two => PI,
            _ => 2. * PI + 44. / 15.,
        }
    }
    pub fn partner(self) -> Self {
        match self {
            Self::One => Self::Two,
            Self::Two => Self::One,
            Self::OneTwo => Self::TwoOne,
            Self::TwoOne => Self::OneTwo,
        }
    }
    pub fn launch(self, x: f64) -> Result<Launch> {
        if !x.is_finite() || x.abs() > 1e6 {
            return Err("invalid profile coordinate");
        }
        Ok(self.point(x))
    }
    pub(crate) fn point(self, x: f64) -> Launch {
        let (u, fold) = match self {
            Self::One => (pulse(x), None),
            Self::Two => (pulse(x), Some(x)),
            Self::OneTwo | Self::TwoOne => {
                let amp = if x.abs() >= 1. {
                    pulse(x.abs() - 2.)
                } else {
                    (1. + x * x) * 0.5
                };
                (
                    amp,
                    Some(if self == Self::OneTwo { x - 2. } else { x + 2. }),
                )
            }
        };
        let Some(z) = fold else {
            return Launch {
                s: x,
                ds: 1.,
                amp: u,
            };
        };
        if z <= -1. {
            return Launch {
                s: x,
                ds: 1.,
                amp: u,
            };
        }
        if z >= 1. {
            return Launch {
                s: x + PI,
                ds: 1.,
                amp: u,
            };
        }
        let shift = 2. * (z.atan() + z / (1. + z * z)) - z + PI / 2.;
        Launch {
            s: x + shift,
            ds: u * u,
            amp: 1. / u,
        }
    }
    /// Evaluate in the actual launch coordinate, without the paired history.
    pub fn at(self, s: f64) -> Result<f64> {
        if !s.is_finite() || s.abs() > 1e6 {
            return Err("invalid launch coordinate");
        }
        if self == Self::One {
            return Ok(pulse(s));
        }
        let (mut a, mut b) = (s - PI, s);
        for _ in 0..54 {
            let m = (a + b) * 0.5;
            if self.point(m).s < s {
                a = m
            } else {
                b = m
            }
        }
        Ok(self.point((a + b) * 0.5).amp)
    }
}
fn pulse(s: f64) -> f64 {
    2. / (1. + s * s)
}

#[derive(Debug, Clone, Copy)]
pub struct Launch {
    pub s: f64,
    pub ds: f64,
    pub amp: f64,
}
/// Two individually single-peaked sources and both ports of their
/// lossless combiner. The launch line gets π. The other π has an exit.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub emitters: [f64; 2],
    pub launch: f64,
    pub side: f64,
}
pub fn combine(x: f64) -> Result<Pair> {
    let u = History::Two.launch(x)?.amp;
    let (a, b) = if x < -1. {
        (u, 0.)
    } else if x > 1. {
        (0., u)
    } else {
        ((1. - x).powi(2) / 4., (1. + x).powi(2) / 4.)
    };
    let q = (1. - (2. / PI - 0.5).sqrt()) / 2.;
    let (l, r) = (q.sqrt(), (1. - q).sqrt());
    let emitters = [a / l, b / r];
    Ok(Pair {
        emitters,
        launch: l * emitters[0] + r * emitters[1],
        side: r * emitters[0] - l * emitters[1],
    })
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Account {
    pub extension: f64,
    pub input: f64,
    pub returned: f64,
    pub heat: f64,
    pub witness: f64,
}
impl Account {
    pub fn error(self) -> f64 {
        self.input - self.returned - self.heat - self.witness
    }
    fn add(&mut self, e: Self, h: f64) {
        self.extension += h * e.extension;
        self.input += h * e.input;
        self.returned += h * e.returned;
        self.heat += h * e.heat;
        self.witness += h * e.witness;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub x: f64,
    pub launch: Launch,
    pub ray: Ray,
    pub wall_age: f64,
    pub arrival: f64,
    pub field: f64,
    pub second_power: f64,
    pub energy: Account,
    pub drive: Differential,
}
/// Two opposed unit-torque drives. Half of each arriving power charges
/// a leaking store. The other half drives its load in proportion to
/// the charge on the opposite side. All unused power leaves elsewhere.
#[derive(Clone, Copy, Debug, Default)]
pub struct Differential {
    pub charge: [f64; 2],
    pub turns: [f64; 2],
    pub unused: f64,
    pub leakage: f64,
}
impl Differential {
    pub fn net(self) -> f64 {
        self.turns[0] - self.turns[1]
    }
    pub fn total(self) -> f64 {
        self.unused
            + self.leakage
            + self.charge.iter().sum::<f64>()
            + self.turns.iter().sum::<f64>()
    }
    /// A store receives at most half the entire initial energy (<6).
    /// Hold the current midpoint input constant and integrate the leak
    /// and travel on that small interval analytically.
    fn step(&mut self, p: f64, q: f64, h: f64, leak: f64) {
        let (area, moment) = leaky_integrals(leak, h);
        let mut mass = [0.; 2];
        for (j, i) in [p / 2., q / 2.].into_iter().enumerate() {
            mass[j] = area * self.charge[j] + moment * i;
            let escaped = leak * mass[j];
            self.leakage += escaped;
            self.charge[j] += i * h - escaped;
        }
        let a = 0.5 * q * mass[0] / 6.;
        let b = 0.5 * p * mass[1] / 6.;
        self.turns[0] += a;
        self.turns[1] += b;
        self.unused += 0.5 * (p + q) * h - a - b;
    }
}
pub(crate) fn leaky_integrals(rate: f64, h: f64) -> (f64, f64) {
    let z = rate * h;
    if z.abs() < 1e-4 {
        let b = h * h * (0.5 - z * (1. / 6. - z * (1. / 24. - z / 120.)));
        return (h - rate * b, b);
    }
    let a = -(-z).exp_m1() / rate;
    (a, (h - a) / rate)
}
#[derive(Clone, Copy, Debug)]
pub struct Reader {
    /// Fraction of the existing drag paid into a matched signal line.
    matched: f64,
    leak: f64,
}
impl Reader {
    pub fn new(matched: f64, leak: f64) -> Result<Self> {
        if !(0.0..=1.).contains(&matched) || !(0.0..=32.).contains(&leak) {
            return Err("invalid drag fraction or leakage");
        }
        Ok(Self { matched, leak })
    }
    /// Recover a positive incoming amplitude from two local powers.
    /// Zero witness fraction or a dark primary leaves the ratio undefined.
    pub fn infer(self, p: f64, q: f64) -> Result<f64> {
        if self.matched == 0. || !p.is_finite() || p <= 0. || !q.is_finite() || q <= 0. {
            return Err("missing power for inversion");
        }
        let v = q / (q + END_DRAG * self.matched * p);
        if !(0. < v && v < 1.) {
            return Err("unresolved speed");
        }
        Ok(v / p.sqrt())
    }
    /// Bounds and stride concern the laboratory table alone. The
    /// incident profiles in the proof have nonzero tails on the real line.
    pub fn observe(
        self,
        world: History,
        radius: u32,
        per_unit: u32,
        stride: u32,
    ) -> Result<Vec<Sample>> {
        if !(4..=256).contains(&radius)
            || !(8..=8192).contains(&per_unit)
            || stride == 0
            || 2 * radius * per_unit > 2_097_152
            || 2 * radius * per_unit / stride > 200_000
        {
            return Err("unavailable measurement resolution");
        }
        let wall = Slide::new(END_DRAG, 0.)?;
        let rate = |x| {
            let l = world.point(x);
            let i = l.amp * l.amp;
            let ray = wall.at(i, 0.);
            let dissipated = END_DRAG * ray.speed.powi(2) / (1. - ray.speed);
            let a = Account {
                extension: ray.growth / 2.,
                input: i,
                returned: i * ray.k,
                heat: (1. - self.matched) * dissipated,
                witness: self.matched * dissipated,
            };
            (l, ray, a)
        };
        let h = 1. / per_unit as f64;
        let n = 2 * radius * per_unit;
        let mut energy = Account::default();
        let mut drive = Differential::default();
        let mut result = Vec::new();
        for j in 0..=n {
            let x = j as f64 * h - radius as f64;
            if j % stride == 0 || j == n {
                let (l, ray, _) = rate(x);
                let d = DELAY + 2. * energy.extension;
                result.push(Sample {
                    x,
                    launch: l,
                    ray,
                    wall_age: l.s + d / 2.,
                    arrival: l.s + d,
                    field: ray.reflect(l.amp),
                    second_power: ray.witness_power(END_DRAG * self.matched),
                    energy,
                    drive,
                })
            }
            if j == n {
                break;
            }
            // Integrate each cell in launch space. The drives receive the
            // mean powers on the corresponding return cell.
            let (a, _, fa) = rate(x);
            let (b, _, fb) = rate(x + 0.5 * h);
            let (c, _, fc) = rate(x + h);
            let mut cell = Account::default();
            let mut dr = 0.;
            for (l, k, w) in [(a, fa, 1.), (b, fb, 4.), (c, fc, 1.)] {
                let ds = w * h * l.ds / 6.;
                dr += ds * (1. + 2. * k.extension);
                cell.add(k, ds)
            }
            energy.add(cell, 1.);
            drive.step(cell.returned / dr, cell.witness / dr, dr, self.leak)
        }
        Ok(result)
    }
}
