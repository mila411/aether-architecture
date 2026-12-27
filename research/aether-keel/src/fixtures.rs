//! Reproducible preparations and a deliberately fallible client. Labels
//! enter only at construction. The client sees exactly two energies.
use crate::{
    balance::Scale,
    bench::{counterfeit, expose, inquire, twin, Reading, Record, Road, Route},
    mechanics::{Body, Rig, Stop},
    Result,
};

pub const PREPARATIONS: [&str; 4] = ["toward", "away", "drift", "aligned"];
pub const WEAK: f64 = 1. / 4096.;
pub const COPY: f64 = 0.75;

pub fn prepare(name: &str) -> Result<Rig> {
    match name {
        "toward" | "away" => Ok(twin(name == "toward")),
        "drift" | "aligned" => counterfeit(name == "aligned"),
        _ => Err("expected toward, away, drift or aligned"),
    }
}
pub fn prepare_road(name: &str, n: usize, wait: f64) -> Result<(Road, Record)> {
    let (rig, log) = expose(prepare(name)?, n, |_| {})?;
    let road = Road::observation(rig);
    let road = if wait == 0. {
        road
    } else {
        road.coast(wait)?.0
    };
    Ok((road, log))
}
pub fn arm(name: &str) -> Result<Rig> {
    Ok(prepare_road(name, 128, 0.5)?.0.rig)
}
pub fn scale(left: &str, right: &str, distance: f64) -> Result<Scale> {
    Ok(Scale {
        arms: [
            crate::balance::place(arm(left)?, distance),
            crate::balance::place(arm(right)?, 1.),
        ],
        reader: Body {
            mass: 1. / 128.,
            x: 0.,
            v: 0.,
        },
        c: 8.,
        light: [WEAK; 2],
    })
}
pub fn termination(s: &str) -> Result<Route> {
    match s {
        "free" => Ok(Route::Free),
        "scheduled" => Ok(Route::Scheduled),
        "ghost" => Ok(Route::Ghost),
        "clamped" => Ok(Route::Clamped),
        "diverted" => Ok(Route::Diverted),
        "absorbed" => Ok(Route::Absorbed),
        _ => Err("unknown route"),
    }
}

pub fn receipt(sent: f64, back: f64) -> Result<&'static str> {
    if !(sent > 0. && back > 0. && sent.is_finite() && back.is_finite()) {
        return Err("expected two positive finite energies");
    }
    Ok(if back > sent { "W" } else { "T" })
}

pub fn ask(name: &str, energy: f64) -> Result<(Record, Reading)> {
    let (mut road, history) = prepare_road(name, 128, 0.5)?;
    road.energy = energy;
    Ok((history, inquire(road)?))
}

#[derive(Debug)]
pub struct Outcome {
    pub during_copy: usize,
    pub during_tail: usize,
    pub cost: f64,
    pub rest: Road,
    pub residual: f64,
    pub momentum_error: f64,
}
/// The external decision is the only input beyond the current state. Both
/// client and price are external to the medium, including the quiet tail.
pub fn apply(mut road: Road, decision: &str) -> Result<Outcome> {
    let (mut during_copy, mut cost, mut de, mut dp) = (0, 0., 0., 0.);
    match decision {
        "copy" => {
            road.energy = COPY;
            let next = inquire(road)?;
            during_copy = next.record.events(Stop::Die).count();
            cost = next.send.cost;
            de = next.residual.abs();
            dp = next.momentum_error.abs();
            road = next.after;
        }
        "original" => {}
        _ => return Err("expected original or copy"),
    }
    let (rest, s) = road.coast(0.5)?;
    Ok(Outcome {
        during_copy,
        during_tail: s.impacts.iter().filter(|e| e.kind == Stop::Die).count(),
        cost,
        rest,
        residual: de + s.residual.abs(),
        momentum_error: dp + s.momentum_error.abs(),
    })
}
