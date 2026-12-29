#![forbid(unsafe_code)]
//! Rebuild the strip measurements. The large refinement and transfer grids
//! are separate so that a small machine can reproduce the central examples.
#[macro_use]
#[path = "../support/csv.rs"]
mod csv;
mod alias;
mod fields;
mod order;
mod strip;
mod witnesses;
use csv::Check;
use std::{env, fs, path::Path};

fn main() -> Check {
    let args: Vec<_> = env::args().collect();
    let [_, dest, mode] = &args[..] else {
        return Err("expected DIRECTORY core|extend|all".into());
    };
    if !matches!(mode.as_str(), "core" | "extend" | "all") {
        return Err("unknown suite".into());
    }
    let dir = Path::new(dest);
    fs::create_dir_all(dir)?;
    if mode != "extend" {
        fields::run(dir)?;
        order::core(dir)?;
        strip::core(dir)?;
        witnesses::run(dir)?;
        alias::run(dir)?;
    }
    if mode != "core" {
        order::extend(dir)?;
        strip::extend(dir)?;
        witnesses::extend(dir)?;
    }
    Ok(())
}
