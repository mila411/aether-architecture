//! Histories with a common present. Rearrangements occur only in a
//! boundary condition. An actual run starts from the resulting past.
use crate::{
    lab::{advance, substeps, Audit, Ring, READ},
    Medium,
};
use aether_loom::lab::First;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swap {
    Axial,
    Light,
    Third,
    All,
}
impl Swap {
    pub fn name(self) -> &'static str {
        match self {
            Self::Axial => "axial",
            Self::Light => "light",
            Self::Third => "third",
            Self::All => "all",
        }
    }
    /// Exchange speeds at the antipode and its neighbour. Every bond
    /// and all three speeds through distance six are untouched.
    pub fn change(self, mut end: Ring, site: usize) -> Ring {
        let a = (site + 7) % 16;
        let b = (site + 8) % 16;
        let (l, r) = (end.line.0[a], end.line.0[b]);
        if matches!(self, Self::Axial | Self::All) {
            end.line.0[a].a = r.a;
            end.line.0[b].a = l.a;
        }
        if matches!(self, Self::Light | Self::All) {
            end.line.0[a].b = r.b;
            end.line.0[b].b = l.b;
        }
        if matches!(self, Self::Third | Self::All) {
            let p = end.wave[a].p;
            end.wave[a].p = end.wave[b].p;
            end.wave[b].p = p;
        }
        end
    }
}

pub fn past(m: Medium, mut w: Ring, ticks: usize) -> Ring {
    w.reverse();
    advance(m, &mut w, substeps(m) * ticks);
    w.reverse();
    w
}

pub fn verdict(lab: &Audit<16>, target: First) -> &'static str {
    let h = lab.history;
    if h.initial != 0 {
        return "initial";
    }
    let Some(a) = h.first.map(|r| r.event) else {
        return "none";
    };
    if a.t < target.t {
        return "prior";
    }
    if a.ties != 1 {
        return "tie";
    }
    if a.t != target.t || a.i != target.i || a.side != target.side {
        return "other";
    }
    "first"
}

/// Replay forwards and compare a newly formed observer's entire sampled
/// one-unit window with the backwards image of the common endpoint.
pub struct Replay {
    pub start: Ring,
    pub end: Ring,
    pub lab: Audit<16>,
    pub initial_clear: bool,
    pub max_local: f64,
    pub max_force: f64,
    pub bound_error: f64,
}
pub fn replay(m: Medium, anchor: Ring, common: Ring, target: First) -> Replay {
    let start = past(m, anchor, target.t);
    let mut end = start;
    let mut compare = past(m, common, READ);
    let sub = substeps(m);
    let mut lab = Audit::default();
    let mut max_local: f64 = 0.;
    let mut max_force: f64 = 0.;
    let mut initial_clear = true;
    let mut bound_error: f64 = 0.;
    let energy = anchor.energy();
    for t in 0..=target.t {
        let floor = if t > 0 {
            lab.interval(m, &mut end, sub)
        } else {
            f64::INFINITY
        };
        lab.observe(t, m, &end, floor);
        let error = (end.energy() - energy).abs();
        assert!(error < 1e-5);
        bound_error = bound_error.max(error);
        if t < target.t - READ && lab.screen.held > 0 {
            initial_clear = false;
        }
        if t >= target.t - READ {
            if t > target.t - READ {
                advance(m, &mut compare, sub);
            }
            let p = end.local(target.i);
            let q = compare.local(target.i);
            max_force = max_force.max((p.force(m) - q.force(m)).abs());
            for (a, b) in p.values().into_iter().zip(q.values()) {
                max_local = max_local.max((a - b).abs());
            }
        }
    }
    Replay {
        start,
        end,
        lab,
        initial_clear,
        max_local,
        max_force,
        bound_error,
    }
}
