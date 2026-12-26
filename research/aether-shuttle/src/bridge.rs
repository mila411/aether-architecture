//! A finite interferometer. The divider and the twisting bearing
//! have separate supports. An independent, matched line carries
//! the second share of work to the far shaft. Reports cost light.
use crate::{
    flight::{Mesh, Roads, Span},
    Pair, Result,
};
pub use aether_selvage::{law::Material, load::Installation};
mod contact;
pub mod dark;
mod feed;
mod road;
use contact::End;
pub use contact::{Account, Bearing};
pub use feed::Feed;
pub use road::Cargo;
use road::{Port, Strip};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    pub material: Material,
    pub span: Span,
    /// Local origins of the two prescribed source profiles. The
    /// receivers are never told how the launches were prepared.
    pub origins: Pair,
    pub meter: Installation,
    pub brakes: Pair,
    scale: Pair,
}
impl Bridge {
    pub fn new(m: Material, half_trip: f64, meter: Installation) -> Self {
        Self {
            material: m,
            span: Span::family(half_trip, m.drift),
            origins: Pair::ZERO,
            meter,
            brakes: Pair(1., 1.),
            scale: Pair(1., 1.),
        }
    }
    /// Keep the total flight, retune the two lengths and move the
    /// preparation on the right. Optionally install optical brakes.
    pub fn stationary(self, brakes: bool) -> Result<Self> {
        self.retune(0., brakes)
    }
    /// Construct a different material for a different platform before
    /// either runs. A unit on each slide can also change in this test.
    pub fn retune(self, u: f64, brakes: bool) -> Result<Self> {
        let m = self.material;
        m.validate()?;
        if self.brakes != Pair(1., 1.) || self.span.drift != m.drift || !(-0.5..=0.5).contains(&u) {
            return Err("expected two plain slides and supported velocities");
        }
        let Pair(p, q) = self.span.times()?;
        let mut axis = Material { drift: u, ..m };
        let a = m.scale();
        let b = axis.scale();
        let ratio = Pair(b.0 / a.0, b.1 / a.1);
        axis.length = Pair(m.length.0 * ratio.0, m.length.1 * ratio.1);
        let h = if brakes { ratio.1 / ratio.0 } else { 1. };
        let gains = Pair(h, 1. / h);
        axis.mobility = Pair(
            m.mobility.0 * ratio.0.powi(2) * gains.0.max(1.),
            m.mobility.1 * ratio.1.powi(2) * gains.1.max(1.),
        );
        axis.validate()?;
        let half = (p + q) * 0.5;
        Ok(Self {
            origins: self.origins + Pair(0., half * (1. + u) - p),
            brakes: gains,
            scale: Pair(b.1, b.0),
            ..Self::new(axis, half, self.meter)
        })
    }
    fn ends(self) -> [End; 2] {
        let m = self.material;
        [Side::Left, Side::Right].map(|side| {
            let left = side == Side::Left;
            let take = |p: Pair| if left { p.0 } else { p.1 };
            End {
                side,
                u: if left { m.drift } else { -m.drift },
                length: take(m.length),
                start: take(self.origins),
                inverse: take(m.inverse),
                mobility: take(m.mobility),
                brake: m.brake,
                h: take(self.brakes),
                scale: take(self.scale),
            }
        })
    }
    pub fn run(
        self,
        f: &Feed,
        n: usize,
        cut: f64,
        right_first: bool,
        audit: impl FnMut(Frame),
    ) -> Result<Run> {
        self.run_resolved(f, n, cut, right_first, audit, |_, _, _, _| {})
    }

    /// As in `run`, also expose each constant interval of matched
    /// shaft input *before* the fee split. Arguments are the local
    /// side, start, duration and power. The pickup exerts no force.
    pub fn run_resolved(
        self,
        f: &Feed,
        n: usize,
        cut: f64,
        right_first: bool,
        mut audit: impl FnMut(Frame),
        mut input: impl FnMut(Side, f64, f64, f64),
    ) -> Result<Run> {
        let mut w = World::new(self, n)?;
        let cells = w.grid.cells(cut)?;
        audit(w.frame);
        for _ in 0..cells {
            w.step(f, right_first, &mut input)?;
            audit(w.frame);
        }
        w.finish(f)
    }
}

/// A single paid report departs for the opposite observer. A local
/// work crossing and a remote report crossing are independent events.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shaft {
    pub work: f64,
    pub sent: f64,
    pub heard: f64,
    pub first: Option<f64>,
    pub receipt: Option<f64>,
    /// Mechanical surplus after a local stroke and before the
    /// incoming report shuts the second matched shaft.
    pub catch: f64,
}
impl Shaft {
    fn receive(&mut self, m: Installation, t: f64, h: f64, work: f64, report: f64, heard: f64) {
        let cross = |p: f64, x: f64, v: f64| {
            if p > 0. && v > 0. && x < p && x + h * v >= p {
                Some(t + (p - x) / v)
            } else {
                None
            }
        };
        // The incoming report closes the pawl. A completed own
        // stroke releases it. Accumulate only a disjoint part of work.
        let until = if self.receipt.is_some() {
            0.
        } else if m.report > 0. && heard > 0. {
            ((m.report - self.heard) / heard).clamp(0., h)
        } else {
            h
        };
        self.catch +=
            ((self.work + until * work - m.price).max(0.) - (self.work - m.price).max(0.)).max(0.);
        self.first = self.first.or_else(|| cross(m.price, self.work, work));
        self.receipt = self.receipt.or_else(|| cross(m.report, self.heard, heard));
        self.work += work * h;
        self.sent += report * h;
        self.heard += heard * h;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub bearing: Bearing,
    pub ledger: Account,
    pub shaft: Shaft,
    pub peak: f64,
    part: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub time: f64,
    pub left: Place,
    pub right: Place,
    pub plus: Cargo,
    pub minus: Cargo,
}
impl Frame {
    pub fn kinetic(self, m: Material) -> f64 {
        self.left.bearing.kinetic(m.inverse.0) + self.right.bearing.kinetic(m.inverse.1)
    }
    pub fn spent(self, m: Material) -> f64 {
        self.left.ledger.spent(m.drift) + self.right.ledger.spent(-m.drift)
    }
    pub fn taken(self, m: Material) -> f64 {
        m.scale()
            .dot(Pair(self.left.ledger.incident, self.right.ledger.incident))
    }
    pub fn work(self) -> Pair {
        Pair(self.left.shaft.work, self.right.shaft.work)
    }
    pub fn received(self) -> Pair {
        Pair(self.left.shaft.heard, self.right.shaft.heard)
    }
    pub fn balance(self, m: Material) -> f64 {
        self.taken(m)
            - self.kinetic(m)
            - self.spent(m)
            - self.work().sum()
            - self.received().sum()
            - self.plus.total()
            - self.minus.total()
    }
    /// Compatibility across both rotating constraints and the road.
    pub fn gap(self) -> f64 {
        let r = self.right.bearing;
        let l = self.left.bearing;
        let (s, c) = l.angle.sin_cos();
        let [v, w] = self.left.ledger.travel;
        (r.plane.rotate(r.angle) - l.near - self.minus.travel + self.plus.travel)
            .norm2()
            .max((l.plane * c + l.near * s - v).norm2())
            .max((l.near * c - l.plane * s - w).norm2())
            .sqrt()
    }
    fn room(self, m: Material) -> f64 {
        self.kinetic(m) + self.plus.light + self.minus.light + self.plus.load
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub rig: Bridge,
    pub end: Frame,
    pub peak: f64,
    pub compatibility: f64,
    pub reserve: f64,
    pub overshoot: f64,
}
impl Run {
    /// A conservative numerical screen with a caller's refinement
    /// allowance. "open" is an admissible answer.
    pub fn outcome(self, margin: f64) -> Result<&'static str> {
        if !(margin > 0. && margin.is_finite()) || self.overshoot > margin {
            return Err("insufficient source margin");
        }
        let f = self.end;
        let price = self.rig.meter.price;
        let future = self.reserve * self.rig.meter.kept();
        let state = |v: f64| {
            if v >= price + margin {
                Some(true)
            } else if v + future + margin < price {
                Some(false)
            } else {
                None
            }
        };
        Ok(match (state(f.work().0), state(f.work().1)) {
            (Some(true), Some(true)) => "both",
            (Some(true), Some(false)) => "left",
            (Some(false), Some(true)) => "right",
            (Some(false), Some(false)) => "neither",
            _ => "open",
        })
    }
}

#[derive(Clone, Debug)]
struct World {
    rig: Bridge,
    grid: Mesh,
    lines: Roads<Strip>,
    frame: Frame,
    steps: usize,
    peak: f64,
    compatibility: f64,
    initial: f64,
}
impl World {
    fn new(rig: Bridge, n: usize) -> Result<Self> {
        let m = rig.material;
        let grid = rig.span.mesh(n)?;
        m.validate()?;
        rig.meter.validate()?;
        if m.drift != rig.span.drift
            || (rig.brakes != Pair(1., 1.) && rig.scale != Pair(1. + m.drift, 1. - m.drift))
            || rig.ends().iter().any(|e| {
                !(-64.0..=64.).contains(&e.start)
                    || !(0.25..=4.).contains(&e.h)
                    || e.launch(0., Bearing::default()) > 0.
            })
        {
            return Err("inconsistent span, start or optical brake");
        }
        let mut frame = Frame::default();
        frame.left.bearing.angle = m.start.0;
        frame.right.bearing.angle = m.start.1;
        Ok(Self {
            rig,
            grid,
            lines: Roads::empty(grid),
            frame,
            steps: 0,
            peak: 0.,
            compatibility: 0.,
            initial: 0.,
        })
    }
    fn advance(&mut self, feed: &Feed, right_first: bool) -> Result<()> {
        self.step(feed, right_first, &mut |_, _, _, _| {})
    }
    fn step(
        &mut self,
        feed: &Feed,
        right_first: bool,
        input: &mut impl FnMut(Side, f64, f64, f64),
    ) -> Result<()> {
        let (for_l, for_r) = self.lines.take();
        let h = self.grid.step();
        let [l, r] = self.rig.ends();
        let f = &mut self.frame;
        let left = Port {
            time: f.time,
            h,
            end: l,
            feed,
            load: self.rig.meter,
        };
        let right = Port {
            time: f.time,
            h,
            end: r,
            feed,
            load: self.rig.meter,
        };
        let (from_l, from_r) = if right_first {
            let y = right.advance(&mut f.right, &for_r, input)?;
            (left.advance(&mut f.left, &for_l, input)?, y)
        } else {
            (
                left.advance(&mut f.left, &for_l, input)?,
                right.advance(&mut f.right, &for_r, input)?,
            )
        };
        f.plus.update(from_l.sum(h), for_r.sum(h));
        f.minus.update(from_r.sum(h), for_l.sum(h));
        self.lines.send(from_l, from_r);
        self.steps += 1;
        f.time = self.steps as f64 * h;
        self.peak = self
            .peak
            .max((f.balance(self.rig.material) + self.initial).abs())
            .max(f.left.peak)
            .max(f.right.peak);
        self.compatibility = self.compatibility.max(f.gap());
        Ok(())
    }
    fn finish(self, feed: &Feed) -> Result<Run> {
        let f = self.frame;
        for (road, account) in [(&self.lines.plus, f.plus), (&self.lines.minus, f.minus)] {
            let mut actual = Cargo::default();
            for cell in road {
                actual.update(cell.sum(self.grid.step()), Cargo::default())
            }
            actual.update(Cargo::default(), account);
            if actual.light.abs()
                + actual.load.abs()
                + actual.report.abs()
                + actual.travel.norm2().sqrt()
                > 1e-8
            {
                return Err("in-flight account mismatch");
            }
        }
        if self.peak > 1e-8 || !self.peak.is_finite() {
            return Err("work account mismatch");
        }
        let unused = feed.supply.sum() - f.taken(self.rig.material);
        Ok(Run {
            rig: self.rig,
            end: f,
            peak: self.peak,
            compatibility: self.compatibility,
            reserve: unused.max(0.) + f.room(self.rig.material),
            overshoot: (-unused).max(0.),
        })
    }
}
