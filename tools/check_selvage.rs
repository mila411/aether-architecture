#![forbid(unsafe_code)]
//! Compare every archived column, then apply the main experimental
//! invariants to the fresh records. No solver is linked here.
mod compare_tables;
use std::{env, fs, path::Path, process::ExitCode};
const FILES: &[(&str, usize)] = &[
    ("runs", 44),
    ("trace", 3366),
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
    ("arcs", 138),
    ("rulers", 22),
    ("coast", 24),
    ("old", 105),
    ("overlap", 109),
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
            | "policy"
            | "status"
            | "frames"
            | "used"
            | "lit"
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
        ("arcs" | "old" | "rulers", "estimate" | "m_b" | "m_c") => 0.0002,
        ("arcs" | "old" | "rulers", "residual") => 0.0005 + 0.1 * b.abs(),
        ("overlap", "dark" | "median" | "high" | "low" | "spread") => 0.0002,
        ("coast", _) if key.ends_with("_gap") => 1e-10,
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
    // The last frame must reproduce each independent work run. The
    // complementary pair spends exactly the same total at every cut.
    let mut totals = std::collections::BTreeMap::new();
    rows(dir, "trace", |r| {
        let key = (r[0].to_owned(), r[1].to_owned());
        let t = value(r[2]);
        let a = value(r[11]);
        let b = value(r[12]);
        assert!((a + b - value(r[16]) - value(r[17])).abs() < 3e-9);
        if let Some((age, x, y)) = totals.insert(key, (t, a, b)) {
            assert!(age < t && x <= a && y <= b);
        } else {
            assert_eq!(t, 0.)
        }
    });
    assert_eq!(totals.len(), 18);
    for file in ["runs", "twins"] {
        rows(dir, file, |r| {
            if r[1] == "plus" {
                if let Some((t, a, b)) = totals.remove(&(r[0].to_owned(), r[2].to_owned())) {
                    assert_eq!(t, value(r[4]));
                    assert!((a - value(r[18])).abs() < 1e-8 && (b - value(r[19])).abs() < 1e-8);
                }
            }
        })
    }
    assert!(totals.is_empty());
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
    for (name, limit) in [("arcs", 0.004), ("old", 0.012)] {
        rows(dir, name, |r| {
            match r[8] {
                "read" => {
                    assert!(value(r[9]) >= 24. && value(r[10]) >= 1e-9 && value(r[11]) <= 0.01);
                    assert!(value(r[13]) > 0. && value(r[14]) > 0.);
                    assert!((value(r[12]) - value(r[2])).abs() < limit);
                }
                "residual" => assert!(value(r[11]) > 0.01 && r[12..].iter().all(|&x| x == "NA")),
                "unresolved" => assert!(r[9..].iter().all(|&x| x == "NA")),
                _ => panic!("unexpected fit"),
            }
            if r[0] == "crossed" {
                assert_eq!(r[8], "unresolved")
            }
        });
    }
    rows(dir, "rulers", |r| {
        let x = |i: usize| value(r[i]);
        let ratio = (1. + x(1)) / (1. - x(1)) * x(2) / x(3);
        assert!((x(4) - (ratio - 1.) / (ratio + 1.)).abs() < 1e-8);
        assert!((x(5) - x(4)).abs() < 0.0001 && x(8) <= 0.01);
        let bright = (1. + x(5)) / (1. - x(5)) * x(9) * x(7) / (x(10) * x(6));
        assert!((x(11) - (bright.sqrt() - 1.) / (bright.sqrt() + 1.)).abs() < 1e-6);
        assert!((x(11) - x(1)).abs() < 1e-6);
    });
    let (mut constant, mut refused, mut false_motion, mut bias) = (0, 0, false, false);
    rows(dir, "overlap", |r| {
        let x = |i: usize| value(r[i]);
        match r[14] {
            "no-fit" => assert!(r[8..14].iter().all(|&v| v == "NA")),
            "unlit" => assert!(x(8).abs() < 1. && r[9..14].iter().all(|&v| v == "NA")),
            "read" | "rejected" => {
                assert!(x(8).abs() < 1. && x(9) > 0.);
                assert!(x(10) <= x(11) && x(11) <= x(12));
                assert!((x(12) - x(10) - x(13)).abs() < 1e-8);
                assert_eq!(r[14] == "read", x(9) >= 24. && x(13) <= 0.001);
                if r[14] == "rejected" {
                    refused += 1;
                } else if x(7) == 0. {
                    assert!((x(11) - x(2)).abs() < 0.0001);
                    constant += 1;
                } else {
                    false_motion |= x(2) == 0. && x(11) > 0.02;
                    bias |= (x(11) - x(2)).abs() > 0.05;
                }
            }
            _ => panic!("unknown overlap status"),
        }
    });
    assert!(false_motion && bias);
    assert_eq!((constant, refused), (42, 16));
    rows(dir, "coast", |r| {
        let x = |i: usize| value(r[i]);
        assert_eq!(x(3), x(1) + 1.);
        for j in [4, 5, 7, 8, 10] {
            assert!(x(j) >= 0. && x(j) < 1e-10)
        }
        assert!(x(6) > 0.01 && x(9) > 0.1);
        assert!(x(11) < 1. && x(12) < 1.);
    });
    rows(dir, "later", |r| {
        assert!(r[7] == "slow" && value(r[5]) > 0.75)
    });
}
fn main() -> ExitCode {
    let status = compare_tables::check("selvage", FILES, compare);
    if status == ExitCode::SUCCESS {
        audits(Path::new(&env::args_os().nth(1).unwrap()));
        println!(
            "Work, receipt, observer, illuminated and dark return and extended-cut checks passed"
        );
    }
    status
}
