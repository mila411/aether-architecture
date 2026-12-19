//! Read two independent sequences of optical displacements and clock
//! hands. Even the lengths and sampling cadences may differ. No lattice,
//! distance, velocity, time coordinate or dispersion law is used here.
use crate::{measure::Reading, Result};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    /// A fractional sample number for matching laboratory records only.
    pub sample: f64,
    /// Unwrapped local rotation, in turns.
    pub turn: f64,
    /// Fitted extremal displacement.
    pub level: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Exchange {
    pub emission: Mark,
    pub reception: Mark,
    pub reflection: Mark,
}
impl Exchange {
    /// Half the two-way duration, in the sender's rotations.
    pub fn distance(self) -> f64 {
        0.5 * (self.reflection.turn - self.emission.turn)
    }
    /// Correction to add to the distant dial under the midpoint convention.
    pub fn correction(self) -> f64 {
        self.emission.turn + self.distance() - self.reception.turn
    }
}

/// A display made from a local orbit. The phase origin is arbitrary.
pub fn turns(trace: &[Reading]) -> Result<Vec<f64>> {
    let mut out = Vec::with_capacity(trace.len());
    let mut last: Option<[f64; 2]> = None;
    let mut turn = 0.;
    for signal in trace {
        let [a, b] = signal.clock;
        if !(a.hypot(b) > 1e-8
            && a.is_finite()
            && b.is_finite()
            && signal.light.is_finite()
            && signal.tilt.is_finite())
        {
            return Err("missing local oscillation");
        }
        if let Some([x, y]) = last {
            let dot = x * a + y * b;
            let cross = x * b - y * a;
            if !(dot > 0. && cross > 0.) {
                return Err("unresolved or reversed clock");
            }
            turn += cross.atan2(dot) / TAU;
        } else {
            turn = b.atan2(a) / TAU;
        }
        last = Some([a, b]);
        out.push(turn);
    }
    Ok(out)
}

// Fit the nearest three samples in *local phase*, with unequal spacing.
fn peak(
    trace: &[Reading],
    time: &[f64],
    sense: fn(&Reading) -> f64,
    sign: f64,
    level: f64,
    after: f64,
) -> Option<Mark> {
    for i in 1..trace.len().saturating_sub(1) {
        let v = sign * sense(&trace[i]);
        let before = sign * sense(&trace[i - 1]);
        let next = sign * sense(&trace[i + 1]);
        if time[i] < after || v < level || v <= before || v < next {
            continue;
        }
        let left = time[i] - time[i - 1];
        let right = time[i + 1] - time[i];
        let a = (v - before) / left;
        let b = (next - v) / right;
        let curvature = (b - a) / (left + right);
        let slope = a + curvature * left;
        let offset = -0.5 * slope / curvature;
        return Some(Mark {
            sample: i as f64 + offset / if offset < 0. { left } else { right },
            turn: time[i] + offset,
            level: sign * (v + 0.5 * slope * offset),
        });
    }
    None
}

#[derive(Clone, Copy, Debug)]
pub struct Marks {
    pub emission: Option<Mark>,
    pub reception: Option<Mark>,
    pub reflection: Option<Mark>,
}

impl Marks {
    pub fn complete(self) -> Option<Exchange> {
        Some(Exchange {
            emission: self.emission?,
            reception: self.reception?,
            reflection: self.reflection?,
        })
    }
}

/// Photometric sensitivity and the recovery interval belong to the
/// readout. This analysis never acts back on the propagating medium.
pub fn read(a: &[Reading], b: &[Reading]) -> Result<Marks> {
    read_after(a, b, 2.)
}

/// Vary only the recovery of the local instrument. The phase interval
/// never enters the medium.
pub fn read_after(a: &[Reading], b: &[Reading], recovery: f64) -> Result<Marks> {
    if !recovery.is_finite() || recovery < 0. {
        return Err("invalid recovery interval");
    }
    let sender = turns(a)?;
    let peer = turns(b)?;
    let emission = peak(a, &sender, |r| r.light, -1., 0.005, f64::NEG_INFINITY);
    let reception = peak(b, &peer, |r| r.light, -1., 0.00014, f64::NEG_INFINITY);
    let reflection =
        emission.and_then(|m| peak(a, &sender, |r| r.light, 1., 0.000065, m.turn + recovery));
    Ok(Marks {
        emission,
        reception,
        reflection,
    })
}

/// A distinct instrument. Its only input besides the hand is axial
/// deflection of the rotating material. Even a dark excitation can
/// move this hand and ring locally. Check with a missing partner and
/// with optical coupling set to zero before interpreting the result.
pub fn read_tilt(a: &[Reading], b: &[Reading]) -> Result<Marks> {
    let sender = turns(a)?;
    let peer = turns(b)?;
    let sense = |r: &Reading| r.tilt;
    let emission = peak(a, &sender, sense, -1., 0.005, f64::NEG_INFINITY);
    let reception = peak(b, &peer, sense, 1., 0.00005, f64::NEG_INFINITY);
    let reflection = emission.and_then(|m| peak(a, &sender, sense, -1., 0.00001, m.turn + 2.));
    Ok(Marks {
        emission,
        reception,
        reflection,
    })
}
