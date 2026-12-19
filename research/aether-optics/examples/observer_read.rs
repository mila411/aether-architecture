//! Offline readout. Compile with rustc alone to remove the simulator.
//! No trial label, lab scale, time, orientation or velocity is accepted.

#[path = "../src/observer/colours.rs"]
pub mod colours;
#[path = "../src/observer/reader.rs"]
pub mod reader;

use reader::Counts;
use std::io::{self, BufRead, Write};

fn parse(row: &str) -> Result<Counts, &'static str> {
    let mut fields = row.split(',');
    let mut next = || {
        fields
            .next()
            .and_then(|n| n.parse().ok())
            .ok_or("expected a 16-bit pulse count")
    };
    let counts = Counts {
        ticks: next()?,
        returns: [next()?, next()?, next()?, next()?],
    };
    if fields.next().is_some() {
        return Err("unexpected extra field");
    }
    Ok(counts)
}

fn read_pairs(
    rows: &mut impl Iterator<Item = io::Result<String>>,
    out: &mut impl Write,
) -> io::Result<()> {
    writeln!(
        out,
        "status,beta,beta_lo,beta_hi,speed_ratio,projection_deg,projection_bound_deg"
    )?;
    while let Some(first) = rows.next() {
        let mut next = || {
            let line = rows
                .next()
                .ok_or_else(|| io::Error::other("incomplete AA AB BA BB group"))??;
            parse(&line).map_err(io::Error::other)
        };
        let group = colours::ColourScan {
            aa: parse(&first?).map_err(io::Error::other)?,
            ab: next()?,
            ba: next()?,
            bb: next()?,
        };
        if let Some(fit) = group.fit().map_err(io::Error::other)? {
            let angle = |rad: Option<f64>| {
                rad.map(|a| format!("{:.6}", a.to_degrees()))
                    .unwrap_or_default()
            };
            writeln!(
                out,
                "fit,{:.9},{:.9},{:.9},{:.9},{},{}",
                fit.beta,
                fit.bounds[0],
                fit.bounds[1],
                fit.ratio,
                angle(fit.projection_rad),
                angle(fit.projection_error_rad)
            )?;
        } else {
            writeln!(out, "unresolved,,,,,,")?;
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    let input = io::stdin();
    let mut rows = input.lock().lines();
    let mut out = io::BufWriter::new(io::stdout().lock());
    match rows.next().transpose()?.as_deref() {
        Some("ticks_aa_ab_ba_bb,x,diagonal,y,anti") => return read_pairs(&mut rows, &mut out),
        Some("ticks,x,diagonal,y,anti") => (),
        _ => return Err(io::Error::other("expected pulse counts only")),
    }
    writeln!(
        out,
        "beta_fit,beta_lo,beta_hi,axis_deg,axis_bound_deg,contrast"
    )?;
    for row in rows {
        let result = parse(&row?)
            .and_then(Counts::rigid_fit)
            .map_err(io::Error::other)?;
        let axis = result
            .axis_rad
            .map(|a| format!("{:.7}", a.to_degrees()))
            .unwrap_or_default();
        writeln!(
            out,
            "{:.10},{:.10},{:.10},{axis},{:.7},{:.10}",
            result.beta,
            result.bounds[0],
            result.bounds[1],
            result.axis_error_rad.to_degrees(),
            result.contrast
        )?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_only_accepts_five_local_counters() {
        assert_eq!(parse("17,8,8,8,8").unwrap().returns, [8; 4]);
        for invalid in [
            "17,8,8,8",
            "17,8,8,8,8,0.4",
            "drift,8,8,8,8",
            "17,8,8,8,65536",
        ] {
            assert!(parse(invalid).is_err());
        }
    }
}
