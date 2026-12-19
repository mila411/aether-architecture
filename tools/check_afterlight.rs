#![forbid(unsafe_code)]
//! Compare the thirteen plain CSV tables with a fresh run, without
//! changing the evidence or recalibrating a reader. See docs/afterlight.
use std::{env, fs, path::Path, process::ExitCode};

const FILES: [(&str, usize); 13] = [
    ("course", 2592),
    ("trials", 306),
    ("waits", 468),
    ("hosts", 738),
    ("tails", 16),
    ("transfer", 146),
    ("power", 168),
    ("shutters", 6727),
    ("envelope", 288),
    ("shared", 216),
    ("gates", 144),
    ("calibration", 396),
    ("scores", 1860),
];

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    let charge = matches!(key.as_bytes(), [b'b' | b'r', b'1'..=b'8']);
    let measured = charge
        || (key == "retained" && table == "envelope")
        || matches!(
            key,
            "captured"
                | "discarded"
                | "background"
                | "bound"
                | "kinetic"
                | "cross"
                | "heat"
                | "emitted"
                | "flying"
                | "received"
                | "aperture"
                | "old_spring"
                | "work"
                | "dissipated"
                | "spring"
                | "err_budget"
                | "err_spring"
                | "peak"
                | "tail"
                | "err_map"
                | "new_flying"
                | "new_received"
                | "exposure"
        );
    if !measured {
        // Includes leading zeros, blank event times, settings, counts and answers.
        return if a == b {
            Ok(0.)
        } else {
            Err("different exact field")
        };
    }
    let number = |s: &str| {
        s.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or("invalid number")
    };
    let (x, y) = (number(a)?, number(b)?);
    let delta = (x - y).abs();
    if delta > 1e-10 {
        return Err("absolute difference above 1e-10");
    }
    let optical = charge
        || matches!(
            key,
            "aperture" | "received" | "new_received" | "emitted" | "bound"
        );
    if optical && (x < 0. || y < 0. || (x == 0.) != (y == 0.)) {
        return Err("negative quantity or changed presence");
    }
    if charge
        && [1e5, 1e7, 1e8]
            .iter()
            .any(|scale| (x * scale).round() != (y * scale).round())
    {
        return Err("changed bin at five, seven or eight places");
    }
    Ok(delta)
}

fn table(name: &str, rows: usize, original: &str, fresh: &str) -> Result<f64, String> {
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

fn run(dir: &Path) -> Result<(), String> {
    let mut total = 0;
    for (name, rows) in FILES {
        let file = format!("{name}.csv");
        let load = |root: &Path| {
            let p = root.join(&file);
            fs::read_to_string(&p).map_err(|e| format!("{} ({e})", p.display()))
        };
        let saved = load(Path::new("docs/afterlight"))?;
        let new = load(dir)?;
        let d = table(name, rows, &saved, &new).map_err(|e| format!("{file}, {e}"))?;
        total += rows;
        println!("{name:12} {rows:5} rows  max |difference| {d:.6e}");
    }
    println!("Verified {total} rows");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().collect();
    let [_, fresh] = args.as_slice() else {
        eprintln!("usage: check_afterlight PATH_TO_NEW_AFTERLIGHT_DIRECTORY");
        return ExitCode::FAILURE;
    };
    if let Err(message) = run(Path::new(fresh)) {
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tolerate_roundoff_without_losing_a_bin_or_a_dark_interval() {
        assert!(compare("hosts", "b1", "0.125", "0.125000000000002").is_ok());
        for (k, a, b) in [
            ("b1", "0.000000004999", "0.000000005001"),
            ("r2", "0", "1e-20"),
            ("received", "1e-11", "0"),
            ("aperture", "1e-16", "0"),
            ("code", "00", "0"),
            ("first", "", "0"),
            ("status", "tie", "unique"),
            ("heat", "NaN", "NaN"),
            ("work", "1.0", "0.99"),
        ] {
            assert!(compare("shared", k, a, b).is_err(), "{k}");
        }
    }

    #[test]
    fn preserve_rows_order_and_exact_settings() {
        let reference = "code,retained\n00,1\n0+,0\n";
        assert_eq!(table("power", 2, reference, reference), Ok(0.));
        for bad in [
            "code,retained\n00,1",
            "code,retained\n0+,0\n00,1",
            "code,retained\n00,1.0\n0+,0",
            "code,retained\n00,1\n0+,0\n0+,0",
            "code,retained\n00,1\n0+,0,0",
            "code,retained\n00,1\n0+",
        ] {
            assert!(table("power", 2, reference, bad).is_err());
        }
    }
}
