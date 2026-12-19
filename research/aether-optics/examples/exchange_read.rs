//! One sheet from one observer, reduced one row at a time. Standard library only.
#![forbid(unsafe_code)]
#[path = "ether_exchange/judge.rs"]
mod judge;
#[path = "ether_exchange/trace.rs"]
mod trace;

#[path = "ether_exchange/again.rs"]
mod again;
#[path = "ether_exchange/hear.rs"]
mod hear;
use judge::{Judge, PER_CLASS, VARIATIONS};

use std::fs::File;
use std::io::{self, BufRead};
use trace::{Trace, LEN};
type Result<T = ()> = std::result::Result<T, &'static str>;

fn parse(line: &str, step: f64) -> Result<Trace> {
    let mut fields = line.split(',');
    let mut out = [0.; LEN];
    for x in &mut out {
        let v = fields
            .next()
            .ok_or("short trace")?
            .parse::<f64>()
            .map_err(|_| "bad sample")?;
        if !(-1.0..=1.0).contains(&v) {
            return Err("invalid tilt");
        }
        *x = if step > 0. {
            (v / step).round() * step
        } else {
            v
        };
    }
    if fields.next().is_some() {
        return Err("extra columns");
    }
    Ok(out)
}

fn lines(input: impl BufRead) -> Result<impl Iterator<Item = Result<String>>> {
    let mut rows = input.lines().map(|r| r.map_err(|_| "read error"));
    if rows.next().ok_or("missing header")?? != trace::single_header() {
        return Err("expected one local trace only");
    }
    Ok(rows)
}

/// One history of unknown identity. Measure changes in local units without
/// supplying an example of the alternate world or asking which was lit.
struct Reference {
    origin: Trace,
    axes: Vec<Trace>,
}

impl Reference {
    fn new(cal: &[Trace]) -> Result<Self> {
        if cal.len() != PER_CLASS || cal[0].iter().all(|&v| v == 0.) {
            return Err("expected one non-silent reference block");
        }
        let axes = judge::basis(
            cal[1..]
                .chunks_exact(2)
                .map(|p| judge::difference(&p[1], &p[0])),
        );
        Ok(Self {
            origin: cal[0],
            axes,
        })
    }

    fn distance(&self, sample: &Trace) -> Option<(f64, f64)> {
        if sample.iter().all(|&v| v == 0.) {
            return None;
        }
        let rms = |v: &Trace| (judge::inner(v, v) / LEN as f64).sqrt();
        let delta = judge::difference(sample, &self.origin);
        Some((rms(&delta), rms(&judge::remove(delta, &self.axes))))
    }
}

fn relative() -> Result {
    let mut records = lines(io::stdin().lock())?.map(|r| parse(&r?, 0.));
    let cal = records
        .by_ref()
        .take(PER_CLASS)
        .collect::<Result<Vec<_>>>()?;
    let model = Reference::new(&cal)?;
    println!("raw_distance,distance");
    for t in records {
        if let Some((raw, d)) = model.distance(&t?) {
            println!("{raw:.12e},{d:.12e}");
        } else {
            println!(",");
        }
    }
    Ok(())
}

const HELP: &str = "Usage: exchange_read [book|reference.csv] [samples [step]] < one_station.csv
  book consumes the first 34 local rows as calibration and reads the rest
  reference.csv supplies 34 rows separately
  exchange_read relative < local.csv  uses one block of 17 unlabelled controls
  exchange_read hear < replies.csv  uses the first four as known replies
  exchange_read again count < combined.csv  uses 2/4/8 matched or 17 direct controls";

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or_else(|| "book".to_string());
    if file == "-h" || file == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    if file == "again" {
        let count = args
            .next()
            .ok_or(HELP)?
            .parse::<usize>()
            .map_err(|_| HELP)?;
        if args.next().is_some() {
            return Err(HELP);
        }
        return again::run(count);
    }
    if file == "relative" {
        if args.next().is_some() {
            return Err(HELP);
        }
        return relative();
    }
    if file == "hear" {
        if args.next().is_some() {
            return Err(HELP);
        }
        return hear::run();
    }
    let n = args
        .next()
        .map_or(Ok(LEN), |s| s.parse::<usize>())
        .map_err(|_| "bad window")?;
    let step = args
        .next()
        .map_or(Ok(0.), |s| s.parse::<f64>())
        .map_err(|_| "bad step")?;
    if args.next().is_some() || !(step == 0. || (1e-16..=1.).contains(&step)) {
        return Err(HELP);
    }
    let mut rows = lines(io::stdin().lock())?;
    let read = |s: Result<String>| parse(&s?, step);
    let cal = if file == "book" {
        rows.by_ref()
            .take(2 * PER_CLASS)
            .map(read)
            .collect::<Result<Vec<_>>>()?
    } else {
        let table =
            io::BufReader::new(File::open(file).map_err(|_| "cannot open reference sheet")?);
        lines(table)?
            .take(2 * PER_CLASS + 1)
            .map(read)
            .collect::<Result<Vec<_>>>()?
    };
    if cal.len() != 2 * PER_CLASS {
        return Err("expected two calibration blocks");
    }
    let judges = (0..=VARIATIONS)
        .step_by(2)
        .map(|k| Judge::new(&cal, k, n))
        .collect::<Result<Vec<_>>>()?;
    println!("raw,raw_error,gain,gain_error,width,width_error,time,time_error,all,all_error");
    for row in rows {
        let t = read(row)?;
        let fields = judges
            .iter()
            .map(|j| {
                j.read(&t).map_or_else(
                    || ",".to_string(),
                    |r| format!("{:.12e},{:.12e}", r.score, r.mismatch),
                )
            })
            .collect::<Vec<_>>();
        println!("{}", fields.join(","));
    }
    Ok(())
}
#[cfg(test)]
#[path = "ether_exchange/archive.rs"]
mod archive;
