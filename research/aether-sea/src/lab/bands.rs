//! The optical process boundary shared by the division and reunion trials.
use crate::Check;
use aether_sea::continuity::Light;
use std::io::{self, Read};

const COLUMNS: &str = "early,crest,late";

pub(super) fn emit(x: Light) {
    println!("{COLUMNS}\n{},{},{}", x.early, x.crest, x.late);
}

pub(super) fn exposures() -> Check<Vec<Light>> {
    let mut data = String::new();
    io::stdin().lock().take(1025).read_to_string(&mut data)?;
    if data.len() > 1024 {
        return Err("oversized light record".into());
    }
    let mut lines = data.lines();
    let mut signals = Vec::new();
    while let Some(header) = lines.next() {
        if header != COLUMNS || signals.len() >= 2 {
            return Err("expected one or two three-band exposures".into());
        }
        let mut row = lines.next().ok_or("missing exposure")?.split(',');
        let mut read = || -> Check<f64> { Ok(row.next().ok_or("missing band")?.parse()?) };
        let x = Light {
            early: read()?,
            crest: read()?,
            late: read()?,
        };
        if row.next().is_some() {
            return Err("extra optical field".into());
        }
        x.contrast()?;
        signals.push(x);
    }
    Ok(signals)
}
