//! A prescribed source lives on each feeder. These are source-side
//! profiles, indexed locally by the retarded label of a single ray.
use super::{Pair, Result, Side};
use aether_selvage::{
    solver::Score,
    source::{Light, Source, Stroke},
};

#[derive(Clone, Debug)]
enum Base {
    Motion(Light),
    Replay(Score),
    Flat([Pair; 2]),
    Empty,
}
#[derive(Clone, Copy, Debug)]
struct Ramp {
    at: f64,
    wave: Pair,
}

#[derive(Clone, Debug)]
pub struct Feed {
    base: Base,
    fronts: [Vec<f64>; 2],
    extra: [Option<Ramp>; 2],
    pub(super) supply: Pair,
}

impl Feed {
    pub fn empty() -> Self {
        Self {
            base: Base::Empty,
            fronts: [vec![], vec![]],
            extra: [None; 2],
            supply: Pair::ZERO,
        }
    }
    pub fn whorl(s: Source, n: usize) -> Result<Self> {
        let l = s.prepare(n)?;
        let edges = if matches!(s.stroke, Stroke::Level | Stroke::Reversed) {
            vec![0., 8., (8. + l.last()) / 2., l.last()]
        } else {
            vec![0., l.last()]
        };
        Ok(Self {
            fronts: [edges.clone(), edges],
            supply: l.supply(),
            base: Base::Motion(l),
            ..Self::empty()
        })
    }
    /// The exact constant-velocity crossed drive of Selvage. The two
    /// vectors are the orthogonal Whorl departures with C rotated.
    pub fn oblique(turn: f64) -> Result<Self> {
        if !turn.is_finite() {
            return Err("invalid input angle");
        }
        Ok(Self {
            base: Base::Flat([Pair(0., 1.), Pair(-1., 0.).rotate(turn)]),
            fronts: [vec![0., 1.], vec![0., 1.]],
            supply: Pair(1., 1.),
            ..Self::empty()
        })
    }
    pub fn replay(s: Score) -> Self {
        let Pair(b, c) = s.lengths();
        Self {
            fronts: [vec![0., b], vec![0., c]],
            supply: s.supply(),
            base: Base::Replay(s),
            ..Self::empty()
        }
    }
    /// An additional, non-overlapping finite ramp on one side. No
    /// change to a prepared score or to any material after launch.
    pub fn then(mut self, side: Side, at: f64, width: f64, wave: Pair) -> Result<Self> {
        let i = side as usize;
        if matches!(self.base, Base::Motion(_))
            || self.extra[i].is_some()
            || !(0.0..=1e5).contains(&at)
            || !(1e-4..=128.).contains(&width)
            || !wave.finite()
            || wave.norm2() > 16.
            || self.fronts[i].last().is_some_and(|x| at - *x < 1e-8)
        {
            return Err("unsupported extra ramp");
        }
        self.extra[i] = Some(Ramp { at, wave });
        self.fronts[i].extend([at, at + width]);
        self.supply = self.supply
            + match side {
                Side::Left => Pair(1., 0.),
                Side::Right => Pair(0., 1.),
            } * (width * wave.norm2());
        Ok(self)
    }
    pub fn supply(&self) -> Pair {
        self.supply
    }
    pub(super) fn front(&self, i: usize, part: usize) -> Option<f64> {
        self.fronts[i].get(part).copied()
    }
    /// One-sided continuation for a trial midpoint during a front search.
    pub(super) fn sample(&self, i: usize, part: usize, s: f64) -> Result<Pair> {
        if part == 0 {
            return Ok(Pair::ZERO);
        }
        let edges = &self.fronts[i];
        let lo = edges[part - 1];
        let hi = self.front(i, part).map_or(f64::INFINITY, |x| x - 1e-12);
        let z = s.clamp(lo, hi);
        if let Some(p) = self.extra[i] {
            if lo == p.at {
                return Ok(p.wave);
            }
            if lo > p.at {
                return Ok(Pair::ZERO);
            }
        }
        // The two-coordinate legacy API evaluates an immutable source.
        // Never read the other arm's launch label or state.
        match &self.base {
            Base::Empty => Ok(Pair::ZERO),
            Base::Flat(x) => Ok(if part == 1 { x[i] } else { Pair::ZERO }),
            Base::Replay(score) => Ok(score.source(Pair(z, z))?[i]),
            Base::Motion(l) => Ok(l.field(Pair(z, z))?[i]),
        }
    }
}
