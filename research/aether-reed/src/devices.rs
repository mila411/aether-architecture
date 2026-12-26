//! Named preparations for reproducible experiments.
use crate::{
    contact::{Return, Rule},
    pressure, Bench, Mount, Result,
};

pub const CASES: &[&str] = &[
    "fixed", "pinned", "split", "shared", "held", "released", "early", "empty", "locked", "short",
    "enough", "loop", "quiet", "separate", "rest", "copy", "wrong", "glass", "motion", "mask",
    "near", "late", "bare",
];
pub fn named(name: &str, n: usize) -> Result<Bench> {
    let mut b = Bench {
        n,
        ..Bench::default()
    };
    let soft = |fee, outlet| Bench {
        n,
        ..Bench::soft(fee, Rule::Energy, outlet)
    };
    match name {
        "fixed" => b.mount = Mount::Clamped,
        "pinned" => b.mount = Mount::Pinned,
        "split" => b.mount = Mount::Split,
        "shared" => {}
        "held" => b = soft(0.0083, Return::Hold),
        "released" => b = soft(0.0083, Return::Witness),
        "early" => b = soft(0.0085, Return::Witness),
        "empty" => b = soft(0.0095, Return::Witness),
        "locked" => b = soft(0.0095, Return::Hold),
        "short" => b = soft(0.0095, Return::Shaft(0.003)),
        "enough" => b = soft(0.0095, Return::Shaft(0.005)),
        "loop" | "quiet" | "separate" => {
            b = soft(0.0095, Return::Shaft(1.));
            if name == "quiet" {
                b.meter.rule = Rule::Travel
            }
            if name == "separate" {
                b.mount = Mount::Split
            }
        }
        "rest" => b.drift = 0.,
        "copy" => {
            b.drift = 0.375;
            b.clock.skew = -0.1875;
            b.post = b.clock;
        }
        "wrong" => b.drift = 0.328125,
        "glass" => b = pressure::specimen(0., 0., n),
        "motion" => b = pressure::specimen(0.375, 0., n),
        "mask" => b = pressure::specimen(0.375, -0.1875, n),
        "near" | "late" => {
            b.mount = if name == "near" {
                Mount::Clamped
            } else {
                Mount::Pinned
            };
            b.meter.fee = 0.027487;
        }
        "bare" => b.meter.fee = 0.,
        _ => return Err("unknown apparatus"),
    }
    Ok(b)
}
