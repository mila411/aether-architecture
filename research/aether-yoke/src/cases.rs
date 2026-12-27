//! Named preparations for the controls. Only the case builder knows
//! their names. The apparatus receives mechanical parameters.
use crate::{joint::Bearing, Result, Rig, Rule};
use std::f64::consts::FRAC_PI_4;

pub const LEVEL: Bearing = Bearing::Locked(FRAC_PI_4);
pub const FREE: Bearing = Bearing::Free {
    inertia: 0.01,
    drag: 0.01,
};
pub const CASES: &[&str] = &[
    "reed",
    "reed-empty",
    "reed-travel",
    "reed-half-percent",
    "loop",
    "empty",
    "one-percent",
    "edge",
    "full",
    "half-percent",
    "held",
    "self",
    "travel",
    "travel-empty",
    "heavier",
    "massive",
    "fixed-flight",
];
pub fn named(key: &str, n: usize) -> Result<Rig> {
    let mut b = Rig::new(n, if key.starts_with("reed") { LEVEL } else { FREE });
    match key {
        "reed" | "loop" => {}
        "empty" | "reed-empty" => b.feed = [0.; 2],
        "one-percent" => b.feed = [0.01, 0.],
        "edge" => b.feed = [0.00915, 0.],
        "full" => b.feed = [1., 0.],
        "half-percent" | "reed-half-percent" => b.feed = [0.005; 2],
        "held" => b.release = [true, false],
        "self" => b.feed = [0., 1.],
        "travel" | "reed-travel" => b.rule = Rule::Travel,
        "travel-empty" => {
            b.rule = Rule::Travel;
            b.feed = [0.; 2];
        }
        "heavier" => {
            b.bearing = Bearing::Free {
                inertia: 0.03,
                drag: 0.01,
            }
        }
        "massive" => {
            b.bearing = Bearing::Free {
                inertia: 10.,
                drag: 0.01,
            }
        }
        "fixed-flight" => b.slide = None,
        _ => return Err("unknown apparatus"),
    }
    Ok(b)
}
