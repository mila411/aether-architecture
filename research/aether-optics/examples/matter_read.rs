//! Standalone reader for the local record. No physics library or key.
#[path = "matter/readout.rs"]
mod readout;
use readout::{Summary, COLUMNS, HEADER};
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};

fn parse(line: &str) -> Result<(u32, [f64; 4]), &'static str> {
    let mut fields = line.split(',');
    let run = fields
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or("invalid run")?;
    let mut number = || {
        fields
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite() && *x >= 0.)
            .ok_or("invalid phase")
    };
    let _launch = number()?;
    let readings = [number()?, number()?, number()?, number()?];
    if fields.next().is_some()
        || readings
            .iter()
            .any(|x| *x <= 0. || *x > f64::from(u32::MAX) / 16.)
    {
        return Err("expected four positive local durations");
    }
    Ok((run, readings))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rows = io::stdin().lock().lines();
    if rows.next().transpose()?.as_deref() != Some(HEADER) {
        return Err("expected the local return log".into());
    }
    let mut books = BTreeMap::<u32, Summary>::new();
    for row in rows {
        let (run, reading) = parse(&row?)?;
        books.entry(run).or_default().add(reading);
    }
    if books.is_empty() {
        return Err("no flashes".into());
    }
    println!("run,{COLUMNS}");
    for (run, summary) in books {
        println!("{run},{}", summary.csv());
    }
    Ok(())
}

#[test]
fn the_local_log_excludes_hidden_inputs() {
    assert!(parse("1,2,0.5,0.5,0.5,0.5").is_ok());
    for bad in [
        "1,2,NaN,0.5,0.5,0.5",
        "1,2,1,2,3",
        "1,2,1,2,3,4,0.35",
        "1,2,1,2,3,0",
    ] {
        assert!(parse(bad).is_err());
    }
}

#[test]
fn the_published_statistics_follow_from_local_records_alone() {
    let mut books = BTreeMap::<u32, Summary>::new();
    for row in include_str!("../../../docs/records/matter_returns.csv")
        .lines()
        .skip(1)
    {
        let (run, v) = parse(row).unwrap();
        books.entry(run).or_default().add(v);
    }
    for row in include_str!("../../../docs/records/matter_paths.csv")
        .lines()
        .skip(1)
    {
        let run = row.split(',').next().unwrap().parse::<u32>().unwrap();
        let summary = books.remove(&run).unwrap().csv();
        assert!(row.ends_with(&format!(",{summary}")), "{run} {summary}");
    }
    assert!(books.is_empty());
}
