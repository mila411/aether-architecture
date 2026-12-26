#![forbid(unsafe_code)]
//! Compare every archived column, then apply the main experimental
//! invariants to the fresh records. No solver is linked here.
mod compare_tables;
use std::{env, fs, path::Path, process::ExitCode};
const FILES: &[(&str, usize)] = &[
    ("runs", 44),
    ("trace", 1575),
    ("twins", 21),
    ("map", 68),
    ("brake", 44),
    ("eyes", 240),
    ("refine", 21),
    ("meters", 52),
    ("witness", 30),
    ("transfer", 68),
    ("delivery", 12),
    ("velocity", 118),
    ("imitation", 24),
    ("poses", 161),
    ("later", 6),
];

fn compare(name: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x.is_empty() || y.is_empty() {
        return Err("empty value");
    }
    if matches!(
        key,
        "n" | "samples"
            | "arm"
            | "steps"
            | "frame"
            | "digits"
            | "j"
            | "outcome"
            | "paid"
            | "rig"
            | "stroke"
            | "wire"
            | "decision"
            | "local"
            | "past"
            | "pair"
    ) {
        return if x == y {
            Ok(0.)
        } else {
            Err("changed label or count")
        };
    }
    if x == "NA" && y == "NA" {
        return Ok(0.);
    }
    let (a, b) = (
        x.parse::<f64>().map_err(|_| "missing number")?,
        y.parse::<f64>().map_err(|_| "missing number")?,
    );
    let gap = (a - b).abs();
    let tol = match (name, key) {
        ("velocity" | "imitation", "estimate" | "copy_estimate" | "y1" | "y2") => 0.0001,
        ("later", "first_slow") => 0.002,
        (
            _,
            "first_A" | "first_B" | "first_fast" | "first_slow" | "first_f" | "first_s"
            | "arrival_f" | "arrival_s",
        ) => 1e-5,
        (_, "error" | "peak_error" | "gap" | "signed_gap" | "power_gap" | "output_gap") => 5e-10,
        _ => 5e-8,
    };
    if gap <= tol {
        Ok(gap)
    } else {
        Err("numerical change")
    }
}

fn rows(root: &Path, table: &str, mut check: impl FnMut(&[&str])) {
    let file = fs::read_to_string(root.join(format!("{table}.csv"))).unwrap();
    for line in file.lines().skip(1) {
        check(&line.split(',').collect::<Vec<_>>())
    }
}
fn value(s: &str) -> f64 {
    let n = s.parse::<f64>().unwrap();
    assert!(n.is_finite());
    n
}
fn audits(dir: &Path) {
    for file in ["runs", "twins"] {
        rows(dir, file, |r| {
            let x = |i: usize| value(r[i]);
            let e = x(11) + x(12) - (13..=19).map(x).sum::<f64>();
            assert!(e.abs() < 1e-6 && x(26) < 1e-6);
            if r[24] == "none" {
                assert!(x(18).max(x(19)) + x(25) < 1.)
            }
            if r[24] == "A" {
                assert!(x(18) > 1. && x(19) + x(25) < 1.)
            }
            if r[24] == "B" {
                assert!(x(19) > 1. && x(18) + x(25) < 1.)
            }
            assert!(x(20) * x(20) <= x(18) * x(19) + 1e-9);
        });
    }
    rows(dir, "meters", |r| {
        for j in 0..2 {
            let work = value(r[5 + j]);
            let sent = value(r[7 + j]);
            let price = value(r[3]);
            let cost = value(r[4]);
            assert!((work * cost - sent * price).abs() < 1e-8);
            assert!(value(r[9 + j]) <= sent);
            if r[13 + j] != "NA" {
                assert!(cost > 0.);
                assert!((value(r[13 + j]) - value(r[11 + j]) - 1. - 4. * cost).abs() < 1e-6);
            } else {
                assert!(cost == 0. || r[11 + j] == "NA")
            }
        }
    });
    rows(dir, "imitation", |r| {
        if r[1] == "1024" {
            for i in [7, 8] {
                assert!((value(r[i]) - value(r[0])).abs() < 0.0005)
            }
            assert!(value(r[9]) < 2e-12 && value(r[10]) < 2e-12);
            assert!(value(r[11]) - value(r[13]) > 0.5);
        }
    });
    rows(dir, "eyes", |r| match r[0] {
        "mirror" => assert!(value(r[12]) < 1e-10),
        "compensated" => assert!(value(r[13]) < 1e-10),
        "input" => (),
        _ => panic!("unknown pair"),
    });
    rows(dir, "later", |r| {
        assert!(r[7] == "slow" && value(r[5]) > 0.75)
    });
}
fn main() -> ExitCode {
    let status = compare_tables::check("selvage", FILES, compare);
    if status == ExitCode::SUCCESS {
        audits(Path::new(&env::args_os().nth(1).unwrap()));
        println!("Work, receipt, observer and extended-cut checks passed");
    }
    status
}
