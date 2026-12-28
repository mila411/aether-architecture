//! A free, two-faced press. The load can run before or after the last
//! reflected front. The client sees only two optical energies.
use crate::{
    optics::{opposed, Exposure, Mirror, Reader},
    Body, Ledger, Load, Result,
};
use std::f64::consts::PI;

/// Energy on the short section *after* a remote Keel mirror has recoiled.
pub const E: f64 = 0.00024413689976654387;
pub const BIN: f64 = 1. / 2_097_152.;

pub fn point() -> Reader {
    Reader {
        mass: 1. / 128.,
        c: 8.,
        force: 0.5,
        drift: 0.,
        mirror: Mirror::Point,
    }
}

pub fn press(zeta: f64, depth: f64) -> Result<Reader> {
    let r = point();
    r.bind(PI / r.period(E), zeta, Load { depth, drag: 1e8 })
}

#[derive(Clone, Copy, Debug)]
pub struct Waiting {
    solid: Reader,
    fronts: [crate::optics::Front; 2],
    step: f64,
    pub first: Exposure<2>,
}

#[derive(Clone, Copy, Debug)]
pub struct Tail {
    pub cost: f64,
    pub ledger: Ledger,
    pub bodies: [Body; 2],
}

/// The simulator pauses at a fixed laboratory section. Verify that both
/// outgoing waves have already passed the two external taps by then.
pub fn deliver(g: f64, zeta: f64, depth: f64, n: usize) -> Result<Waiting> {
    if !(g.abs() <= 2. && (64..=2048).contains(&n)) {
        return Err("invalid spacing or refinement");
    }
    let solid = press(zeta, depth)?;
    let tau = solid.period(E);
    let step = tau / n as f64;
    let fronts = opposed(E, g * solid.c * tau);
    let first = solid.follow(fronts, step, Some(4. * tau), |_| {})?;
    for i in 0..2 {
        let side = if i == 0 { -1. } else { 1. };
        let distance = -first.end.depth[i] + side * first.surfaces[i].x;
        if distance <= 0.5 * solid.c * tau {
            return Err("reply still in flight");
        }
    }
    Ok(Waiting {
        solid,
        fronts,
        step,
        first,
    })
}

impl Waiting {
    /// The external source pays for another balanced pair one scale length
    /// farther out on each arm. The quiet control runs for the same duration.
    pub fn finish(self, decision: &str) -> Result<Tail> {
        self.finish_at(decision, 1.)
    }

    pub fn finish_at(self, decision: &str, path: f64) -> Result<Tail> {
        if !(0.25..=4.).contains(&path) {
            return Err("copy path outside the guide");
        }
        let Self {
            solid,
            mut fronts,
            step,
            first,
        } = self;
        let tau = solid.period(E);
        let duration = 8. * tau;
        match decision {
            "original" => {
                let (bodies, ledger) = solid.quiet(first.surfaces, step, duration)?;
                Ok(Tail {
                    cost: 0.,
                    ledger,
                    bodies,
                })
            }
            "copy" => {
                for f in &mut fronts {
                    f.gap += path * solid.c * tau;
                }
                let x = solid.start(first.surfaces, fronts, step, Some(duration), |_| {})?;
                Ok(Tail {
                    cost: 2. * E,
                    ledger: x.end.ledger,
                    bodies: x.surfaces,
                })
            }
            _ => Err("expected original or copy"),
        }
    }
}

/// With the light clear, the centre coasts. The internal energy decreases.
/// During a loaded stroke it must be at least k*depth²/2.
pub fn future_bound(bodies: [Body; 2], depth: f64) -> f64 {
    let b = point();
    let omega = PI / b.period(E);
    let [l, r] = bodies;
    let q = l.x - r.x;
    let v = l.v - r.v;
    b.mass * (v * v + omega * omega * (q * q - depth * depth)).max(0.) / 8.
}

/// A fallible external receipt. Missing light also pays for motion and loss.
pub fn listen([l, r]: [f64; 2]) -> Result<&'static str> {
    if !(l > 0. && r > 0. && (l + r).is_finite()) {
        return Err("expected two positive energies");
    }
    Ok(if 2. * E - (l + r) >= BIN { "W" } else { "T" })
}
