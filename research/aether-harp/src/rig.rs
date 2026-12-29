//! Reproducible apparatus settings. The trip point was chosen after a
//! pilot on the open road. It is a passive display on the lamp, never a
//! term in the mechanical law. Its failures outside calibration are data.
use crate::{Setup, Spring};
pub const TRIP: f64 = -0.03016342;
pub fn signal(axial: f64) -> bool {
    axial >= TRIP
}

/// Frozen selection 132, trained only on grids 32 and 64. Reading
/// this ideal dial takes no further energy from the lamp.
pub const SPIN_MARK: f64 = 0.397442;

/// Calibrated at 32 and 64 only. The rotor passes this band in both
/// preparations. Accept an illuminated sample only in a faint part of it.
pub fn duet_signal(spin: f64, power: f64) -> bool {
    (0.3964..0.39663).contains(&spin) && power > 0. && power <= 0.0008
}

/// Post hoc, only for the four stop histories at n=64. Distinguish
/// the early compression even in the absence of the later ones.
pub fn early_signal(spin: f64, power: f64) -> bool {
    (0.368..0.368021).contains(&spin) && power > 0. && power <= 0.00001
}

pub fn prepare(name: &str, n: usize) -> Option<Setup> {
    let mut s = Setup {
        n,
        ..Setup::default()
    };
    match name {
        "eight" => (),
        "sixteen" => {
            s.load.spring = Spring::Harmonic {
                omega: std::f64::consts::FRAC_PI_8,
            }
        }
        "free" => s.load.spring = Spring::Free,
        "catch" | "assist" | "return" => {
            let (f, w) = match name {
                "catch" => (14., 22.),
                "assist" => (14., 40.),
                _ => (19., 19.),
            };
            let omega = f / 16.;
            s.load.spring = Spring::Wells {
                d: w / (2000. * omega),
                omega,
            };
        }
        "duet" | "unguarded" => {
            s = prepare("slack", n)?;
            s.load.gear = -1.;
            let omega = std::f64::consts::FRAC_PI_4;
            s.load.spring = if name == "duet" {
                Spring::Guarded {
                    omega,
                    gap: 0.024,
                    pad: 1.5,
                }
            } else {
                Spring::Harmonic { omega }
            };
        }
        "live" | "slack" | "leaky" | "faint" | "strong" => {
            s.load.spring = if matches!(name, "slack" | "leaky" | "strong") {
                Spring::Free
            } else {
                Spring::Pad {
                    gap: 0.04,
                    omega: 1.5,
                }
            };
            s.tap = 0.25;
            s.gap = if name == "leaky" {
                None
            } else {
                Some((0.23, 0.002))
            };
            s.load.yield_speed = 0.025;
            s.load.gear = 4.;
            s.dose = match name {
                "faint" => 0.24975,
                "strong" => 0.2525,
                _ => 0.25,
            };
        }
        "pad" | "bare" | "open" | "narrow" | "dim" | "bright" | "full" => {
            s.load.spring = if matches!(name, "bare" | "dim" | "bright") {
                Spring::Free
            } else {
                Spring::Pad {
                    gap: 0.04,
                    omega: 1.,
                }
            };
            s.tap = if name == "full" { 1. } else { 0.01 };
            s.gap = match name {
                "open" => None,
                "narrow" => s.gap,
                _ => Some((0.22, 0.002)),
            };
            if name == "dim" {
                s.dose = 0.24999;
            }
            if name == "bright" {
                s.dose = 0.25001;
            }
        }
        _ => return None,
    }
    Some(s)
}
