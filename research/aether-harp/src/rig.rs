//! Reproducible apparatus settings. The trip point was chosen after a
//! pilot on the open road. It is a passive display on the lamp, never a
//! term in the mechanical law. Its failures outside calibration are data.
use crate::{Setup, Spring};
pub const TRIP: f64 = -0.03016342;
pub fn signal(axial: f64) -> bool {
    axial >= TRIP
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
