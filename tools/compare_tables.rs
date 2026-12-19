//! Shared row, column and order checks for standalone archive tools.
use std::{env, fs, path::Path, process::ExitCode};
type Compare = fn(&str, &str, &str, &str) -> Result<f64, &'static str>;

pub fn table(
    compare: Compare,
    name: &str,
    rows: usize,
    original: &str,
    fresh: &str,
) -> Result<f64, String> {
    let mut before = original.lines();
    let mut after = fresh.lines();
    let header = before.next().ok_or("empty reference")?;
    if after.next() != Some(header) {
        return Err("different header".into());
    }
    let keys: Vec<_> = header.split(',').collect();
    let mut peak = 0_f64;
    for i in 0..rows {
        let line = i + 2;
        let mut a = before
            .next()
            .ok_or_else(|| format!("missing reference line {line}"))?
            .split(',');
        let mut b = after
            .next()
            .ok_or_else(|| format!("missing new line {line}"))?
            .split(',');
        for &key in &keys {
            let (Some(x), Some(y)) = (a.next(), b.next()) else {
                return Err(format!("short line {line}"));
            };
            let error =
                compare(name, key, x, y).map_err(|why| format!("line {line}, {key} ({why})"))?;
            peak = peak.max(error);
        }
        if a.next().is_some() || b.next().is_some() {
            return Err(format!("extra field on line {line}"));
        }
    }
    if before.next().is_some() || after.next().is_some() {
        return Err("extra row".into());
    }
    Ok(peak)
}

fn run(
    dir: &Path,
    reference: &Path,
    files: &[(&str, usize)],
    compare: Compare,
) -> Result<(), String> {
    let mut total = 0;
    for (name, rows) in files.iter().copied() {
        let file = format!("{name}.csv");
        let load = |root: &Path| {
            let p = root.join(&file);
            fs::read_to_string(&p).map_err(|e| format!("{} ({e})", p.display()))
        };
        let saved = load(reference)?;
        let new = load(dir)?;
        let d = table(compare, name, rows, &saved, &new).map_err(|e| format!("{file}, {e}"))?;
        total += rows;
        println!("{name:12} {rows:5} rows  max |difference| {d:.6e}");
    }
    println!("Verified {total} rows");
    Ok(())
}

pub fn check(study: &str, files: &[(&str, usize)], compare: Compare) -> ExitCode {
    let args: Vec<_> = env::args_os().collect();
    let [_, fresh] = args.as_slice() else {
        eprintln!("usage: check_{study} PATH_TO_NEW_DIRECTORY");
        return ExitCode::FAILURE;
    };
    if let Err(message) = run(
        Path::new(fresh),
        &Path::new("docs").join(study),
        files,
        compare,
    ) {
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
