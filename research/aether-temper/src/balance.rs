//! A pair of signed settings. No signs survive as inputs to the evolution.
use crate::{Result, Setup, A, B, C};

pub const DESIGNS: [&str; 4] = ["near", "skew", "far", "sealed"];

pub fn prepare(a: i8, c: i8, prior: i8, speed: f64, design: &str) -> Result<Setup> {
    if [a, c, prior].iter().any(|v| !(-1..=1).contains(v)) || !speed.is_finite() {
        return Err("settings must be -1, 0 or 1 and speed must be finite");
    }
    let lengths = match design {
        "near" | "sealed" => [3, 3],
        "skew" => [2, 4],
        "far" => [6, 6],
        _ => return Err("unknown design"),
    };
    let mut s = Setup {
        lengths: lengths.map(|l| l * 64),
        ..Setup::default()
    };
    for (i, setting) in [(A, a), (C, c)] {
        let x = f64::from(setting);
        s.heads[i].y = 4. * x;
        s.heads[i].e = -x;
        if design == "sealed" {
            s.materials[i].rate = 0.;
        }
    }
    s.heads[B].v = speed * f64::from(prior);
    Ok(s)
}
