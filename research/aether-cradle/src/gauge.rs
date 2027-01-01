//! A second local account using the midpoint force, with bounds
//! for uniformly rounded readings and an optional unknown order.
use crate::{sight::Reading, Cradle};

#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub low: f64,
    pub high: f64,
}
impl Range {
    fn new(value: f64, radius: f64) -> Self {
        Self {
            low: value - radius,
            high: value + radius,
        }
    }
    fn intersect(self, r: Self) -> Option<Self> {
        let low = self.low.max(r.low);
        let high = self.high.min(r.high);
        (low <= high).then_some(Self { low, high })
    }
    fn union(self, r: Self) -> Self {
        Self {
            low: self.low.min(r.low),
            high: self.high.max(r.high),
        }
    }
    fn product(self, r: Self) -> Self {
        let x = [
            self.low * r.low,
            self.low * r.high,
            self.high * r.low,
            self.high * r.high,
        ];
        Self {
            low: x.into_iter().fold(f64::INFINITY, f64::min),
            high: x.into_iter().fold(f64::NEG_INFINITY, f64::max),
        }
    }
    pub fn sign(self) -> Option<i8> {
        if self.low > 0. {
            Some(1)
        } else if self.high < 0. {
            Some(-1)
        } else {
            None
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Gauge {
    l: f64,
    b: f64,
    boost: f64,
    coupling: f64,
}
impl Cradle {
    /// Both candidate substep orders are calibrated together.
    pub fn gauge(&self) -> Gauge {
        let s = self.setting();
        let h = 1. / s.rate as f64;
        let k = s.k.iter().zip(s.reach).map(|(k, a)| k * a * a).sum::<f64>();
        let l = (1. + k).sqrt();
        let b = ((18. + k + if s.depths[1] > 0 { 4. } else { 0. }) / 8.).sqrt();
        Gauge {
            l: (l * h * 0.5).tan() / l,
            b: (b * h * 0.5).tan() / b,
            boost: 1. / (l * h * 0.5).cos(),
            coupling: (1. + k) * (b * h * 0.25).tan() / b,
        }
    }
}
impl Gauge {
    /// Probe travel relative to the hand, and the negative average
    /// receiver pull along that displacement. Their product is work.
    fn factors(self, a: Reading, b: Reading, swapped: bool) -> (f64, f64) {
        let pull = 0.5 * ((a.probe_speed - b.probe_speed) / self.l - (a.probe + b.probe));
        if swapped {
            let dx = self.l * (a.probe_speed + b.probe_speed)
                - self.b * self.boost * (a.hand_speed + b.hand_speed);
            (dx, pull)
        } else {
            (
                b.probe - a.probe,
                pull + 0.5 * self.coupling * (a.hand_speed - b.hand_speed),
            )
        }
    }
    /// Point estimate. Rounding errors can still reverse the sign.
    pub fn estimate(self, a: Reading, b: Reading, swapped: bool) -> f64 {
        let (dx, f) = self.factors(a, b, swapped);
        dx * f
    }
    /// Each input can differ by half a quantum from truth. Keep only
    /// orders compatible with the full pass. A result containing zero
    /// abstains. None indicates inconsistent or nonfinite readings.
    /// Conservative in real arithmetic with a numerical guard in f64.
    pub fn bound(self, a: Reading, b: Reading, quantum: f64, order: Option<bool>) -> Option<Range> {
        let mut size = 1_f64;
        for v in a.values().into_iter().chain(b.values()) {
            if !v.is_finite() {
                return None;
            }
            size = size.max(v.abs());
        }
        if !quantum.is_finite() || quantum < 0. {
            return None;
        }
        let q = quantum + 256. * f64::EPSILON * size;
        let db = b.hand - a.hand;
        let dx = b.probe - a.probe;
        let dl = self.l * (a.probe_speed + b.probe_speed);
        let expected_b = self.b * (a.hand_speed + b.hand_speed);
        let candidate = |swapped| {
            let (travel, pull) = self.factors(a, b, swapped);
            let mut x = Range::new(dx, q);
            let mut noise = 1. + 1. / self.l;
            if swapped {
                Range::new(db, q).intersect(Range::new(expected_b, q * self.b))?;
                x = x.intersect(Range::new(travel, (self.l + self.b * self.boost) * q))?;
            } else {
                x = x.intersect(Range::new(dl - db, (self.l + 1.) * q))?;
                noise += self.coupling;
            }
            let r = x.product(Range::new(pull, 0.5 * q * noise));
            (r.low.is_finite() && r.high.is_finite()).then_some(r)
        };
        match order {
            Some(s) => candidate(s),
            None => match (candidate(false), candidate(true)) {
                (Some(u), Some(v)) => Some(u.union(v)),
                (u, v) => u.or(v),
            },
        }
    }
}
