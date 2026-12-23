//! A local load with a yield stress. The integral is the deformation
//! delivered to the outside. The load consults only the current jump.
use crate::{flux::root, Field, Flux, Result};

/// One integration interval. Drawing knots may subdivide active time.
/// Neither endpoint nor the number of intervals is a physical output.
#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub start: f64,
    pub end: f64,
    pub amount: f64,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Yield {
    pub peak: f64,
    pub work: f64,
    pub heat: f64,
    /// Part of heat accounted by decay after the sharp climb bound
    /// excludes both any further output and a change of peak.
    pub tail_heat: f64,
    pub first: Option<f64>,
    pub last: Option<f64>,
}

impl Flux {
    fn segment(self, lo: f64, hi: f64, g: f64) -> Result<Option<Turn>> {
        // On each side of the vertex of (1+m t)(1+n t) the
        // jump is monotone. No sampling interval can miss a burst.
        let a = self.gap(lo) > g;
        let b = hi.is_finite() && self.gap(hi) > g;
        let (start, end) = match (a, b) {
            (false, false) => return Ok(None),
            (true, true) => (lo, hi),
            _ => {
                let dt = root(hi.is_finite().then_some(hi - lo), |t| {
                    let v = self.gap((lo + t).min(hi));
                    if a {
                        v <= g
                    } else {
                        v >= g
                    }
                })?;
                if a {
                    (lo, (lo + dt).min(hi))
                } else {
                    ((lo + dt).min(hi), hi)
                }
            }
        };
        if !(start < end && end.is_finite()) {
            return Err("yield interval below resolution");
        }
        // Restart the same analytic flux at the crossing to avoid
        // cancellation with energy already dissipated before it.
        let shifted = Self {
            jump: self.gap(start),
            left: self.left / (1. + self.left * start),
            right: self.right / (1. + self.right * start),
            tail: None,
        };
        let span = end - start;
        let amount = shifted.loss(span) - span * (g.powi(3) / 12.);
        if !(amount > 0. && amount.is_finite()) {
            return Err("yield work below resolution");
        }
        Ok(Some(Turn { start, end, amount }))
    }

    fn above(self, end: Option<f64>, g: f64, mut deliver: impl FnMut(Turn)) -> Result<()> {
        // A positive stationary point inside the flight can only
        // be a minimum of the jump, between slopes of opposite signs.
        let hi = end.unwrap_or(f64::INFINITY);
        let mut lo = 0.;
        if self.left * self.right < 0. && self.left + self.right > 0. {
            let turn = -0.5 * (self.left.recip() + self.right.recip());
            if turn > 0. && turn < hi {
                if let Some(earned) = self.segment(0., turn, g)? {
                    deliver(earned);
                }
                lo = turn;
            }
        }
        if let Some(earned) = self.segment(lo, hi, g)? {
            deliver(earned);
        }
        Ok(())
    }
}

/// Integrate local excess power. All retrospective statistics,
/// including the absolute dates in the callback, are laboratory data.
pub fn mill(mut u: Field, g: f64, mut record: impl FnMut(Turn)) -> Result<Yield> {
    if !(g > 0. && g.is_finite() && g.powi(3) > 0. && g.powi(3).is_finite()) {
        return Err("positive resolvable yield threshold required");
    }
    let initial = u.energy();
    let steady = 0.5 * u.momentum().powi(2) / u.period();
    let mut out = Yield::default();
    let mut now = 0.;
    let period = u.period();
    loop {
        // Remaining jumps can be no larger than L/t. Only the
        // accountant may use this bound. It sends no event to the load.
        if now > 0. && period / now < g.min(out.peak) {
            out.tail_heat = (u.energy() - steady).max(0.);
            out.heat += out.tail_heat;
            break;
        }
        let f = u.flight()?;
        for (i, &front) in f.fluxes().iter().enumerate() {
            if front.jump() == 0. {
                continue;
            }
            let cap = f.capacity(i);
            let mut work = 0.;
            let high = f
                .duration()
                .map_or(front.jump(), |dt| front.jump().max(front.gap(dt)));
            if !high.is_finite() {
                return Err("unresolved peak");
            }
            out.peak = out.peak.max(high);
            if high > g {
                front.above(f.duration(), g, |mut e| {
                    e.start += now;
                    e.end += now;
                    out.first = Some(out.first.unwrap_or(e.start).min(e.start));
                    out.last = Some(out.last.unwrap_or(e.end).max(e.end));
                    work += e.amount;
                    record(e);
                })?;
            }
            if work > cap * (1. + 1e-10) {
                return Err("work exceeds dissipation");
            }
            out.work += work;
            out.heat += (cap - work).max(0.);
        }
        let Some(next) = f.next()? else { break };
        now += f.duration().unwrap();
        u = next;
    }
    let total = out.work + out.heat + steady;
    if !total.is_finite()
        || (total - initial).abs() > 1e-8 * initial
        || out.last.is_some_and(|t| !t.is_finite())
    {
        return Err("unresolved yield account");
    }
    Ok(out)
}
