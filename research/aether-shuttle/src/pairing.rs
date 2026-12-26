//! Place the report which has just arrived inside one round trip.
//! The laboratory below samples the reader. The reader uses positions.
use crate::{
    bridge::{Shaft, Side},
    clock::{Clock, Dials, Station},
    combined::GAIN,
    shuttle::{Trial, CUT},
    Pair, Result,
};

#[derive(Clone, Debug, Default)]
pub struct Card {
    /// Contact and mass positions along the local path.
    pub motion: Vec<Pair>,
    pub own: f64,
    pub receipt: Dials,
}

#[derive(Clone, Copy, Debug)]
pub struct Threshold {
    pub linear: f64,
    pub integrated: f64,
}
impl Threshold {
    /// Right minus left completion, as a fraction of a round trip.
    pub fn lag(self, drift: f64) -> Option<f64> {
        (drift.abs() < 1.).then_some((drift - self.integrated) / 2.)
    }
}

// Integrate dX/(J+Y-X) along a polygonal path. No step has a date.
// The element has the dimensions of time divided by local mass.
fn elapsed(points: &[Pair], lo: f64, hi: f64, kick: f64) -> Option<f64> {
    let mut sum = 0.;
    for p in points.windows(2) {
        let [a, b] = [p[0], p[1]];
        let x = lo.max(a.0);
        let y = hi.min(b.0);
        if x >= y {
            continue;
        }
        let slope = (b.1 - a.1) / (b.0 - a.0);
        let m = a.1 + (x - a.0) * slope;
        let start = kick + x - m;
        let delta = (y - x) * (1. - slope);
        if start.min(start + delta) <= 1e-10 {
            return None;
        }
        let r = delta / start;
        let factor = if r.abs() < 1e-12 {
            1. - r / 2.
        } else {
            r.ln_1p() / r
        };
        sum += slope * (y - x) * factor / start;
    }
    (sum > 0. && sum.is_finite()).then_some(sum)
}

impl Card {
    /// Both reports have to straddle the local completion in the
    /// sense that it lies within the last full return. A silent line,
    /// stopped mass or missing part of the path gives no fraction.
    pub fn threshold(&self, side: Side, through: f64, impulse: f64) -> Option<Threshold> {
        let sent = self.receipt.compare(through)?.sent;
        let end = self.receipt.here;
        if !(sent < self.own
            && self.own < end
            && impulse >= 0.
            && impulse.is_finite()
            && self.motion.first()?.0 <= sent
            && self.motion.last()?.0 >= end
            && self.motion.iter().all(|p| p.finite()))
            || self
                .motion
                .windows(2)
                .any(|p| p[1].0 <= p[0].0 || p[1].1 < p[0].1)
        {
            return None;
        }
        let before = elapsed(&self.motion, sent, self.own, impulse)?;
        let after = elapsed(&self.motion, self.own, end, impulse)?;
        let sign = if side == Side::Left { 1. } else { -1. };
        Some(Threshold {
            linear: sign * (2. * (self.own - sent) / (end - sent) - 1.),
            integrated: sign * (before - after) / (before + after),
        })
    }
}

fn interpolate(a: Station, b: Station, k: f64) -> (Dials, f64) {
    let t = |x: f64, y: f64| x + (y - x) * k;
    let [p, q, r, s] = a.dials.values();
    let [x, y, z, w] = b.dials.values();
    (
        Dials {
            here: t(p, x),
            once: t(q, y),
            twice: t(r, z),
            thrice: t(s, w),
        },
        t(a.mass_position, b.mass_position),
    )
}

struct Camera {
    card: Card,
    own: f64,
    notice: f64,
    previous: Station,
    closed: bool,
}
impl Camera {
    fn from(s: Shaft) -> Result<Self> {
        Ok(Self {
            card: Card {
                motion: vec![Pair::ZERO],
                ..Card::default()
            },
            own: s.first.ok_or("missing local stroke")?,
            notice: s.receipt.ok_or("missing incoming report")?,
            previous: Station::default(),
            closed: false,
        })
    }
    fn expose(&mut self, t: f64, s: Station, n: usize, marks: usize) {
        if self.closed || t == 0. {
            return;
        }
        let a = self.previous;
        let sample = |time: f64| interpolate(a, s, ((time - t) * n as f64 + 1.).clamp(0., 1.));
        if t >= self.own && self.card.own == 0. {
            self.card.own = sample(self.own).0.here;
        }
        let (end, x) = if t >= self.notice {
            sample(self.notice)
        } else {
            (s.dials, s.mass_position)
        };
        loop {
            let y = self.card.motion.len() as f64 / marks as f64;
            if y >= end.here - 1e-13 {
                break;
            }
            let k = (y - a.dials.here) / (s.dials.here - a.dials.here);
            self.card.motion.push(Pair(y, interpolate(a, s, k).1));
        }
        if t >= self.notice {
            self.card.receipt = end;
            self.card.motion.push(Pair(end.here, x));
            self.closed = true;
        }
        self.previous = s;
    }
}

/// Reconstruct the two clock lanes of a deterministic trial. The dates
/// here are for the simulator to close each *local* exposure only.
/// The two cards are never combined inside the computation of a speed.
pub fn cards(t: &Trial, n: usize, marks: usize) -> Result<[Card; 2]> {
    if !(4..=4096).contains(&marks) {
        return Err("unsupported pitch resolution");
    }
    let mut left = Camera::from(t.run.end.left.shaft)?;
    let mut right = Camera::from(t.run.end.right.shaft)?;
    let c = Clock {
        span: t.run.rig.span,
        through: GAIN,
        ..Clock::default()
    };
    let r = c.run(n, CUT, |at, l, h| {
        left.expose(at, l, n, marks);
        right.expose(at, h, n, marks)
    })?;
    let starts = t.run.rig.origins;
    if !left.closed
        || !right.closed
        || r.ticks[0].first().ok_or("missing left pitch")?.age != starts.0
        || r.ticks[1].first().ok_or("missing right pitch")?.age != starts.1
    {
        return Err("clock lanes did not reproduce the trigger");
    }
    Ok([left.card, right.card])
}
