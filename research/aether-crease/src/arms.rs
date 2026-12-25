//! Swell's decaying odd mode, with two empty deformable arms.
//! Compute the flight analytically. The only sampling is the outside
//! quadrature of opposing drive powers and their leaky stores.
use crate::{guide::Slide, Result};
use std::f64::consts::PI;
pub const TAP: f64 = 0.75;
pub const SHORT: f64 = 1.;
pub const EXTRA: f64 = PI / 3.;
pub const RATE: f64 = std::f64::consts::LN_2 / PI;
const LEAK: f64 = 0.25;

#[derive(Clone, Copy, Debug)]
pub struct Arm {
    start: f64,
    slide: Option<Slide>,
    initial: f64,
}
fn primitive(v: f64) -> f64 {
    2. / (1. - v) - (-v * v).ln_1p()
}
fn power(u: f64) -> f64 {
    TAP * (-RATE * u).exp()
}
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub launch: f64,
    pub intensity: f64,
    pub delay: f64,
    /// Work spent on rays up to this label at their own contacts.
    pub heat: f64,
}
impl Arm {
    /// None locks an end. A zero or negative drag is invalid.
    pub fn new(start: f64, drag: Option<f64>) -> Result<Self> {
        if !(0.1..=10.).contains(&start) || drag.is_some_and(|x| !(0.25..=100.).contains(&x)) {
            return Err("unsupported arm");
        }
        let slide = drag.map(|value| Slide::new(value, 0.)).transpose()?;
        let initial = slide.map_or(0., |j| primitive(j.at(TAP, 0.).speed));
        Ok(Self {
            start,
            slide,
            initial,
        })
    }
    fn at(self, s: f64) -> Arrival {
        let p = power(s);
        let Some(g) = self.slide else {
            return Arrival {
                launch: s,
                intensity: p,
                delay: self.start,
                heat: 0.,
            };
        };
        let ray = g.at(p, 0.);
        let extra = (self.initial - primitive(ray.speed)) / RATE;
        let input = -TAP * (-RATE * s).exp_m1() / RATE;
        Arrival {
            launch: s,
            intensity: p * ray.k * ray.k,
            delay: self.start + extra,
            heat: 2. * input - 0.5 * g.drag() * extra,
        }
    }
    pub fn final_delay(self) -> f64 {
        self.start
            + if self.slide.is_some() {
                (self.initial - 2.) / RATE
            } else {
                0.
            }
    }
    pub fn arrival(self, r: f64) -> Result<Option<Arrival>> {
        if !(0.0..=512.).contains(&r) {
            return Err("invalid age");
        }
        if r < self.start {
            return Ok(None);
        }
        Ok(Some(self.inverse(r)))
    }
    fn inverse(self, r: f64) -> Arrival {
        let (mut lo, mut hi) = (0., r - self.start);
        if self.slide.is_some() {
            // Monotone even when the two modes later agree.
            for _ in 0..52 {
                let mid = (lo + hi) / 2.;
                if mid + self.at(mid).delay < r {
                    lo = mid
                } else {
                    hi = mid
                }
            }
        }
        self.at(hi)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    arms: [Arm; 2],
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Record {
    pub time: f64,
    pub lag: f64,
    pub delays: [f64; 2],
    /// m=2 first, then m=1, following Swell's one/two convention.
    pub contrast: [f64; 2],
    pub stored: [f64; 2],
    pub travel: [f64; 2],
    pub absorbed: f64,
    pub heat: f64,
    pub remaining: f64,
}
impl Record {
    pub fn residual(self) -> f64 {
        self.absorbed + self.heat + self.remaining - 2. * TAP / RATE
    }
}
impl Pair {
    pub fn new(short: Option<f64>, long: Option<f64>) -> Result<Self> {
        Ok(Self {
            arms: [Arm::new(SHORT, short)?, Arm::new(SHORT + EXTRA, long)?],
        })
    }
    pub fn ends(self) -> [f64; 2] {
        self.arms.map(Arm::final_delay)
    }
    fn point(self, t: f64, joined: bool) -> Record {
        let a = self.arms[0].inverse(t);
        let b = if joined {
            self.arms[1].inverse(t)
        } else {
            Arrival {
                launch: 0.,
                intensity: 0.,
                delay: SHORT + EXTRA,
                heat: 0.,
            }
        };
        let lag = a.launch - b.launch;
        let scale = 2. * (a.intensity * b.intensity).sqrt();
        Record {
            time: t,
            lag,
            delays: [a.delay, b.delay],
            contrast: [scale * (2. * lag).cos(), scale * lag.cos()],
            absorbed: a.intensity + b.intensity,
            heat: a.heat + b.heat,
            remaining: (power(a.launch) + power(b.launch)) / RATE,
            ..Record::default()
        }
    }
    /// Integrate the single-arm prelude separately at the front. The
    /// reported records start at the first common observation.
    pub fn observe(self, per_unit: u32, stride: u32) -> Result<Vec<Record>> {
        if !(4..=1024).contains(&per_unit) || stride == 0 {
            return Err("invalid arm resolution");
        }
        let m = 2 * per_unit;
        let h = EXTRA / m as f64;
        let mut paid = 0.;
        for i in 0..=m {
            let w = if i == 0 || i == m {
                1.
            } else if i % 2 == 1 {
                4.
            } else {
                2.
            };
            paid += w * h * self.point(SHORT + h * i as f64, false).absorbed / 3.;
        }
        let n = 128 * per_unit;
        let h = 1. / per_unit as f64;
        let decay = (-LEAK * h / 2.).exp();
        let mut total = [0.; 2];
        let mut stored = [0.; 2];
        let mut out = Vec::new();
        let mut left = self.point(SHORT + EXTRA, true);
        out.push(Record {
            absorbed: paid,
            ..left
        });
        for i in 1..=n {
            let t = SHORT + EXTRA + h * i as f64;
            let mid = self.point(t - h / 2., true);
            let end = self.point(t, true);
            paid += h * (left.absorbed + 4. * mid.absorbed + end.absorbed) / 6.;
            for j in 0..2 {
                let [p, q, r] = [left, mid, end].map(|x| x.contrast[j]);
                total[j] += h * (p + 4. * q + r) / 6.;
                stored[j] =
                    stored[j] * decay * decay + h * (p * decay * decay + 4. * q * decay + r) / 6.;
            }
            if i % stride == 0 || i == n {
                let travel = std::array::from_fn(|j| total[j] - stored[j]);
                out.push(Record {
                    stored,
                    travel,
                    absorbed: paid,
                    ..end
                });
            }
            left = end;
        }
        Ok(out)
    }
}
