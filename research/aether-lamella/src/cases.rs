//! Reproducible settings. No case label or bench event enters the step.
use crate::{
    bench::{Past, Trial},
    rate, Pickup, Result, MARK,
};

pub const CASES: [&str; 5] = ["base", "clear", "edge", "firm", "soft"];
pub const MODES: [&str; 9] = [
    "normal", "bare", "bond", "swap", "skew", "other", "elastic", "heavy", "long",
];

pub fn trial(case: &str, q: usize) -> Result<Trial> {
    rate(q)?;
    // A single change to the firm reference, with all three stations
    // using the same shear stiffness and the original force limit.
    if let Some(value) = case.strip_prefix("k=") {
        let k = value.parse::<f64>().map_err(|_| "bad shear stiffness")?;
        if !(0.015625..=65536.).contains(&k) {
            return Err("shear stiffness outside range");
        }
        let mut t = trial("firm", q)?;
        t.setup.surface.shear = k;
        return Ok(t);
    }
    let mut t = Trial {
        q,
        ..Trial::default()
    };
    if matches!(case, "clear" | "firm" | "soft") {
        t.setup = t.setup.compliant(256.)
    }
    let a = &mut t.setup.surface;
    let b = &mut t.setup.bridge;
    match case {
        "base" => {}
        "clear" => {
            a.share = 0.125;
            a.bond = 16.;
            a.shear = 8.;
            a.strength = 32.;
            b.z = 0.125;
            b.length = [2; 3];
        }
        "edge" => {
            a.share = 0.125;
            a.bond = 128.;
            a.viscosity = 0.03125;
            a.shear = 32.;
            b.z = 0.125;
            b.length = [2; 3];
        }
        "firm" | "soft" => {
            a.share = 0.5;
            a.bond = 32.;
            a.shear = 61.;
            if case == "soft" {
                a.shear = 3. / 16.;
                a.strength = 32.;
            }
            b.z = 2.;
            b.length = [1; 3];
        }
        _ => return Err("unknown material"),
    }
    Ok(t)
}

pub fn prepare(case: &str, q: usize, past: &str, mode: &str) -> Result<Trial> {
    let mut t = trial(case, q)?;
    t.past = Past::ALL
        .into_iter()
        .find(|v| v.name() == past)
        .ok_or("unknown history")?;
    let b = &mut t.setup.bridge;
    match mode {
        "normal" => {}
        "bare" => b.z = 0.,
        "bond" => t.setup.surface.pickup = Pickup::Bond,
        "swap" => t.setup.reverse = true,
        "skew" => b.length[0] += 1,
        "other" => b.length[1] += 1,
        "elastic" => b.load.limit = 256. * MARK,
        "heavy" => b.load.mass = 1.,
        "long" => b.length = [16; 3],
        _ => return Err("unknown contrast"),
    }
    Ok(t)
}
