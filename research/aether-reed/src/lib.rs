#![forbid(unsafe_code)]
//! Reed. The duration and delivered power of a report depend on what
//! else is travelling. Dates belong to propagation and to the audit.
pub mod aperture;
pub mod contact;
pub mod devices;
mod driver;
pub mod fold;
pub mod line;
pub mod pressure;
pub mod reader;
pub mod wire;

use aether_shuttle::{
    flight::Span,
    shuttle::{CUT, FEE},
    thermal::Sample,
};
pub use aether_shuttle::{Pair, Result};
use contact::{Meter, Pawl, Rule, Sight};
use driver::Supply;
use fold::Slide;
use line::{transport, Pass, Trace};

/// Which modes can move which support? Pinned retains a clamped
/// clock while the matched reports are free to move their own guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mount {
    Clamped,
    Pinned,
    Split,
    Shared,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bench {
    pub n: usize,
    pub drift: f64,
    pub mount: Mount,
    pub clock: Slide,
    pub post: Slide,
    pub meter: Meter,
    pub extra: bool,
    pub reverse: bool,
}
impl Default for Bench {
    fn default() -> Self {
        Self {
            n: 256,
            drift: 0.25,
            mount: Mount::Shared,
            clock: Slide::STANDARD,
            post: Slide::STANDARD,
            meter: Meter {
                fee: FEE,
                reflect: 0.,
                rule: Rule::Travel,
                outlet: contact::Return::Witness,
            },
            extra: false,
            reverse: false,
        }
    }
}

/// Entries in log are laboratory samples. The reader uses local
/// displacements and paid thresholds, never the indices of this array.
#[derive(Clone, Debug)]
pub struct Run {
    pub bench: Bench,
    pub origins: Pair,
    pub probe: Option<f64>,
    pub left: Vec<Sample>,
    pub log: [Vec<Sight>; 2],
    pub catches: [Pawl; 2],
    /// The post fold also carries the clock in the shared mounting.
    pub post: Trace,
    pub separate_clock: Option<Trace>,
    pub bridge_error: f64,
    pub bridge_reserve: f64,
    pub bridge_overshoot: f64,
}

pub(crate) fn pitch(log: &[Sight], n: usize, target: f64) -> Option<f64> {
    let k = log.partition_point(|s| s.dials.here < target);
    let a = log.get(k.checked_sub(1)?)?.dials.here;
    let b = log.get(k)?.dials.here;
    (b > a).then(|| (k as f64 - 1. + (target - a) / (b - a)) / n as f64)
}
impl Run {
    pub fn pitch(&self, side: usize, mark: usize) -> Option<f64> {
        pitch(self.log.get(side)?, self.bench.n, mark as f64)
    }
    pub fn lag(&self) -> Option<f64> {
        Some(self.catches[1].own? - self.catches[0].own?)
    }
    /// A negative result needs a bound on future work. The original
    /// bridge bound does not cover a connected return or a new lamp.
    pub fn stroke(&self, side: usize, margin: f64) -> Option<bool> {
        let p = self.catches.get(side)?;
        if !(margin.is_finite() && margin > 0. && self.bridge_overshoot <= margin) {
            return None;
        }
        let price = aether_shuttle::shuttle::STROKE;
        if p.kept > price + margin {
            Some(true)
        } else if self.bench.meter.outlet.share() == 0.
            && p.kept + self.bench.meter.kept() * self.bridge_reserve + margin < price
        {
            Some(false)
        } else {
            None
        }
    }

    pub fn residual(&self) -> f64 {
        self.bridge_error.max(self.post.ledger.error.abs()).max(
            self.separate_clock
                .as_ref()
                .map_or(0., |a| a.ledger.error.abs()),
        )
    }
}

impl Bench {
    /// The softer specimen was chosen after exploring the clock drive.
    pub fn soft(fee: f64, rule: Rule, outlet: contact::Return) -> Self {
        let m = Slide {
            stiffness: 0.25,
            drag: 0.75,
            skew: 0.,
        };
        Self {
            clock: m,
            post: m,
            meter: Meter {
                fee,
                rule,
                outlet,
                reflect: 0.,
            },
            ..Self::default()
        }
    }
    fn halves(self) -> [f64; 2] {
        [(1. + self.drift) * 0.5, (1. - self.drift) * 0.5]
    }

    fn check(self) -> Result<()> {
        let m = self.meter;
        if !(64..=4096).contains(&self.n)
            || !self.n.is_power_of_two()
            || !(m.fee == 0. || (1e-5..=0.125).contains(&m.fee))
            || !(0.0..=0.875).contains(&m.reflect)
            || !(0.0..=1.).contains(&m.outlet.share())
            || (self.mount == Mount::Shared && self.clock != self.post)
        {
            return Err("unsupported mesh, shared material or report split");
        }
        self.clock.mount(self.drift)?;
        self.post.mount(self.drift)?;
        Span::family(0.5, self.drift).mesh(self.n)?.cells(CUT)?;
        Ok(())
    }

    fn lamps(self, log: &[Vec<Sight>; 2]) -> Result<Pair> {
        let trigger = |i: usize| pitch(&log[i], self.n, 1.).ok_or("missing first local pitch");
        Ok(Pair(trigger(0)?, trigger(1)?))
    }

    /// A causal prefix supplies the first two triggers. If another
    /// lamp is fitted it opens on the third left pitch *with the
    /// earlier reports present*. Recheck those releases in the
    /// resulting coupled experiment.
    pub fn run(self) -> Result<Run> {
        self.check()?;
        let clock = matches!(self.mount, Mount::Shared | Mount::Split).then_some(self.clock);
        let quiet = transport(self, true, None, clock)?;
        let origins = self.lamps(&quiet.log)?;
        let probe = if self.extra {
            let at = if self.mount == Mount::Shared {
                let supply = Supply::from_lamps(self, origins, None)?;
                let early = transport(self, true, Some(&supply), clock)?;
                pitch(&early.log[0], self.n, 3.)
            } else {
                pitch(&quiet.log[0], self.n, 3.)
            };
            Some(at.ok_or("missing probe trigger")?)
        } else {
            None
        };
        let supply = Supply::from_lamps(self, origins, probe)?;
        let common = self.mount == Mount::Shared;
        let law = (self.mount != Mount::Clamped).then_some(self.post);
        let Pass {
            mut log,
            catches,
            trace,
        } = transport(self, common, Some(&supply), law)?;
        let separate_clock = if common {
            None
        } else {
            for (entries, records) in log.iter_mut().zip(&quiet.log) {
                for (s, c) in entries.iter_mut().zip(records) {
                    s.dials = c.dials;
                    s.mass = c.mass;
                }
            }
            Some(quiet.trace)
        };
        if self.lamps(&log)? != origins || (self.extra && pitch(&log[0], self.n, 3.) != probe) {
            return Err("a lamp would have changed its own release");
        }
        Ok(Run {
            bench: self,
            origins,
            probe,
            left: supply.left,
            log,
            catches,
            post: trace,
            separate_clock,
            bridge_error: supply.error,
            bridge_reserve: supply.unused,
            bridge_overshoot: supply.overshoot,
        })
    }
}
