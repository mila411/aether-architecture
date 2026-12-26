//! Work in the departing light. Both extra loads are attached from
//! birth. A fixed quarter-turn on one travelling vector aligns the two
//! tangents, then a balanced mixer pays the sum and difference loads.
use crate::{
    contact::{Mount, Rotor},
    light::{Line, Past, LENGTH},
    trial::{pass, Reading},
    Pair, Result,
};
use std::f64::consts::PI;

pub const WIDTH: f64 = PI / 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    Level,
    Reversed,
}
impl Query {
    pub fn label(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::Reversed => "reversed",
        }
    }
    /// Leading coefficient of |q|^2 / amplitude^2 for the free mount.
    pub fn coefficient(self) -> f64 {
        let a = match self {
            Self::Level => 1.,
            Self::Reversed => 2f64.sqrt() - 1.,
        };
        2. * (a / 5.).powi(2)
    }
    /// The two profiles have identical instantaneous power. Reversing
    /// the transverse velocity halfway gives zero net displacement.
    pub fn illuminate(self, past: Past, amplitude: f64, mount: Mount, n: usize) -> Result<Reading> {
        if !matches!(past, Past::Positive | Past::Negative)
            || !(1. / 65536. ..=1.).contains(&amplitude)
            || !(256..=16384).contains(&n)
        {
            return Err("unsupported release");
        }
        self.through(past, Pair(amplitude, 0.), WIDTH, mount, n)
    }
    /// Alternative illumination, including light returned by a moving
    /// guide. The receiver never reads a propagation or profile label.
    pub fn through(
        self,
        past: Past,
        field: Pair,
        width: f64,
        mount: Mount,
        n: usize,
    ) -> Result<Reading> {
        if !(64..=16384).contains(&n) {
            return Err("invalid resolution");
        }
        let preparation = Line::sample(LENGTH, 8 * n, |t| past.field(t))?;
        let first = Line::sample(width / 2., n, |_| field)?;
        let second = Line::sample(width / 2., n, |_| match self {
            Self::Level => field,
            Self::Reversed => field * (-1.),
        })?;
        pass(mount, 0., &[preparation, first, second], |_| {})
    }
}

/// After the supplied light has passed, the rotor radiates into the
/// same lines. These diagnostics neither start nor stop an exposure.
#[derive(Clone, Copy, Debug)]
pub struct Silence {
    pub initial: Pair,
    pub remaining: Pair,
    pub decay: f64,
}
impl Silence {
    pub fn after(r: Rotor) -> Result<Self> {
        let d = r.motion().q.norm2() + r.mount().lever().powi(2);
        if d < 1e-16 {
            // Enormous time in a fingerprint of rounding would have
            // physical consequences. The exact zero case needs a proof.
            return Err("unresolved radius, do not extrapolate");
        }
        Ok(Self {
            initial: r.ledger().mixed,
            remaining: r.tail()?.mixed,
            decay: 2. * d / r.mount().inertia(),
        })
    }
    pub fn limit(self) -> Pair {
        self.initial + self.remaining
    }
    pub fn at(self, t: f64) -> Result<Pair> {
        if t < 0. || !t.is_finite() {
            return Err("invalid dark duration");
        }
        Ok(self.initial + self.remaining * (-(-self.decay * t).exp_m1()))
    }
    /// A finite whole turn after the last ray. Equality at infinity
    /// does not count. A mark already passed needs its earlier trace.
    pub fn times(self) -> Result<[Option<f64>; 2]> {
        let crossing = |b: f64, w: f64| -> Result<Option<f64>> {
            if b >= 1. {
                return Err("load already finished in the light");
            }
            if w <= 1. - b {
                return Ok(None);
            }
            let t = -((b - 1.) / w).ln_1p() / self.decay;
            if !t.is_finite() || t <= 0. {
                return Err("unresolved dark crossing");
            }
            Ok(Some(t))
        };
        Ok([
            crossing(self.initial.0, self.remaining.0)?,
            crossing(self.initial.1, self.remaining.1)?,
        ])
    }
    pub fn sole(self) -> Result<Option<(&'static str, f64)>> {
        match self.times()? {
            [Some(t), None] => Ok(Some(("sum", t))),
            [None, Some(t)] => Ok(Some(("difference", t))),
            [None, None] => Ok(None),
            _ => Err("both ports receive a turn"),
        }
    }
}
