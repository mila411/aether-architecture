#![forbid(unsafe_code)]
//! Check the schema, every value and the main physical claims.
//! Run from the repository root. No solver is linked here.
mod compare_tables;
use std::{env, fs, path::Path, process::ExitCode};
const TABLES: &[(&str, usize)] = &[
    ("rhythm", 1935),
    ("marks", 455),
    ("glass", 84),
    ("echoes", 45),
    ("circuits", 48),
    ("adaptive", 368),
    ("pairing", 128),
    ("delivery", 16),
    ("tipping", 12),
    ("races", 128),
    ("film", 579),
    ("boundaries", 20),
    ("decisions", 48),
    ("spans", 44),
    ("collapse", 22),
    ("dark", 156),
    ("copies", 72),
    ("thermal", 216),
    ("positions", 3328),
    ("thresholds", 144),
    ("order", 42),
    ("nulls", 81),
];
fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    if a.is_empty() || b.is_empty() {
        return Err("empty value");
    }
    if matches!(
        key,
        "n" | "mark"
            | "ticks_l"
            | "ticks_r"
            | "mirror"
            | "pulse"
            | "accepted"
            | "bounce"
            | "step"
            | "method"
            | "pitch"
            | "wire"
            | "decision"
            | "word_l"
            | "word_r"
            | "outcome"
            | "boundary"
            | "side"
            | "mode"
            | "word"
            | "rig"
            | "load"
            | "action"
            | "control"
            | "extra"
            | "count"
            | "lamps"
            | "marks"
            | "digits"
            | "samples"
            | "lit"
            | "wind"
            | "order"
            | "agrees"
            | "pass"
    ) || (table == "thermal" && matches!(key, "consistent" | "dark"))
        || (table == "spans" && key == "light")
        || a == "NA"
        || b == "NA"
    {
        return if a == b {
            Ok(0.)
        } else {
            Err("different category or missing measurement")
        };
    }
    let x = a.parse::<f64>().map_err(|_| "bad reference")?;
    let y = b.parse::<f64>().map_err(|_| "bad value")?;
    if !x.is_finite() || !y.is_finite() {
        return Err("nonfinite measurement");
    }
    let limit = match (table, key) {
        ("positions", _) => 1e-10,
        ("nulls", "dark") | ("order", "dark") => 0.002,
        ("order", "dual" | "corrected" | "nominal") => 1e-4,
        ("spans", "first_l" | "first_r" | "receipt_l" | "receipt_r") => 1e-5,
        (
            "thermal",
            "nominal" | "corrected" | "spread" | "scatter" | "captured" | "forward" | "backward",
        ) => 1e-4,
        (_, "peak" | "gap" | "error" | "deficit") => 1e-10,
        _ => 5e-8,
    };
    if (x - y).abs() > limit {
        Err("measurement changed")
    } else {
        Ok((x - y).abs())
    }
}
fn rows(root: &Path, name: &str, mut op: impl FnMut(&[&str])) {
    let s = fs::read_to_string(root.join(format!("{name}.csv"))).unwrap();
    for r in s.lines().skip(1) {
        op(&r.split(',').collect::<Vec<_>>())
    }
}
fn num(x: &str) -> f64 {
    x.parse().unwrap()
}
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 2e-8, "{x} {y}")
}

fn check(root: &Path) {
    let mut first = [false; 2];
    rows(root, "marks", |r| {
        if r[2] == "8" && r[1] == "0.999" {
            near(num(r[5]) - num(r[0]), 0.001626071);
            near(num(r[12]), 0.499278170);
            near(num(r[13]), 0.500903688);
            first[usize::from(num(r[5]) > 0.)] = true;
        }
    });
    assert!(first.iter().all(|p| *p));
    rows(root, "glass", |r| {
        let v = |i: usize| num(r[i]);
        near(v(14) + v(15) + v(16) + v(17), 2. * v(3));
        assert!(v(18) < 1e-9);
        if r[1] == "0.78" && r[3] == "0.5" {
            assert_eq!(&r[10..12], ["4", "3"]);
            assert!(v(12) > 4. && v(13) < 4.)
        }
    });
    rows(root, "echoes", |r| {
        near(num(r[4]), num(r[13]) + num(r[14]) + num(r[15]));
        if r[0] == "layer" && r[1] != "0" && r[2] == "3" {
            assert!(num(r[19]) > 0.1 && r[20] == "false")
        }
    });
    rows(root, "circuits", |r| {
        near(num(r[10]) + num(r[11]) + num(r[12]), 1.);
        if r[1] == "9" {
            assert_eq!(num(r[11]) > 0.46, r[0] != "twin")
        }
    });
    rows(root, "adaptive", |r| {
        near(num(r[13]) + num(r[14]) + num(r[15]), 1. / 64.);
        if r[1] == "1" {
            assert_eq!(r[9], "NA")
        }
        if r[9] != "NA" {
            assert!(
                (num(r[9])
                    - if matches!(r[0], "moving" | "brake") {
                        1. / 3.
                    } else {
                        0.
                    })
                .abs()
                    < 2e-6
            )
        }
    });
    rows(root, "pairing", |r| {
        if r[11] != "NA" {
            assert!(num(r[7]) < num(r[6]))
        }
        if r[2] == "40" && r[1] == "servo" {
            assert_eq!((num(r[12]) - num(r[13])).abs() > 0.1, r[0] == "brake");
        }
    });
    rows(root, "tipping", |r| {
        near(num(r[4]), num(r[5]) + num(r[10]) + num(r[11]));
        if r[1] == "3" && matches!(r[0], "moving" | "brake") {
            near(num(r[5]), 0.125);
            near(num(r[11]), if r[0] == "moving" { 0.45 } else { 0.5 });
        }
    });
    let mut count = 0;
    rows(root, "races", |r| {
        let v = |i: usize| num(r[i]);
        assert!(v(30) < 1e-9 && v(31) < 1e-9);
        near(v(4) + v(5), 2.);
        if r[13] != "NA" {
            near(v(13), v(11) + v(5))
        }
        if r[14] != "NA" {
            near(v(14), v(10) + v(4))
        }
        if r[3] == "0.015625" {
            count += 1;
            assert_eq!(&r[25..28], ["SRTW", "SRTW", "both"]);
            assert!(v(15) > 1. / 128. && v(16) > 1. / 128.);
            near(v(17), v(14) + v(5) - 0.5 * (-1. / (128. * v(16))).ln_1p());
            near(v(18), v(13) + v(4) - 0.5 * (-1. / (128. * v(15))).ln_1p());
            assert_eq!(v(12) > 0., v(0) > 0.16);
            if r[1] == "256" {
                near(v(12) - v(0), -0.158153914);
                near(v(23), 3.194051650);
                near(v(24), 3.293836435)
            }
        }
        if r[3] == "0.0234375" {
            assert_ne!(r[17], "NA");
            assert_eq!(r[18], "NA");
            assert!(v(15) < 1. / 128.)
        }
        if r[3] == "0.03125" {
            assert_eq!(r[27], "right");
            assert!(v(8) + v(28) < v(2))
        }
    });
    assert_eq!(count, 28);
    rows(root, "boundaries", |r| {
        assert!(num(r[2]) < num(r[3]));
        if r[1] != "left_exhaustion" {
            assert!(num(r[4]) * num(r[5]) < 0.)
        }
    });
    rows(root, "spans", |r| {
        let v = |i: usize| num(r[i]);
        let sum = (10..=19).map(v).sum::<f64>();
        near(sum, v(9));
        assert!(v(27) < 1e-9 && v(28) < 1e-9);
        if r[0] == "free" && r[1] == "reversed" && r[2] == "joined" && r[3] == "1" {
            assert_eq!(
                r[24],
                if r[6] == "0.03125" {
                    "neither"
                } else {
                    "right"
                }
            );
        }
    });
    rows(root, "copies", |r| {
        if r[1] == "matched" {
            assert!(r[7..12].iter().all(|v| num(v) < 1e-9));
            if r[0] == "moving" {
                assert!(num(r[12]) > 0.1 && num(r[13]) > 1e-5 && num(r[14]) > 1e-5)
            }
        }
    });
    rows(root, "dark", |r| {
        if r[2] == "-1" {
            match r[0] {
                "keep" => assert!(r[11..16].iter().all(|x| num(x) < 1e-10)),
                "reverse" => assert!(num(r[11]) > 0.05 && num(r[13]) > 0.001),
                "relight" => assert!(num(r[12]) > 0.15),
                _ => unreachable!(),
            }
        }
    });
    rows(root, "thermal", |r| {
        if &r[..5] == ["0", "2048", "4096", "2", "1"] && r[7] == "0" {
            if r[5] == "0.9" {
                assert!(num(r[13]) > 0.03 && num(r[17]).abs() < 1e-4)
            }
            if r[6] == "0.005" {
                assert!(num(r[17]) < -0.05 && r[19] == "true")
            }
        }
    });
    let mut last = [0.; 3];
    rows(root, "positions", |p| {
        let x = [num(p[5]), num(p[6]), num(p[7])];
        assert!((0..3).all(|i| x[i] >= last[i]));
        last = x;
    });
    let mut fine = 0;
    rows(root, "thresholds", |r| {
        let critical = num(r[0]) - num(r[4]);
        near(num(r[5]), critical);
        if r[3] == "1024" {
            fine += 1;
            for estimate in &r[8..] {
                assert!((num(estimate) - critical).abs() < 1e-6);
            }
        }
    });
    assert_eq!(fine, 36);
    let mut supported = 0;
    rows(root, "order", |r| {
        let u = num(r[0]);
        let lag = num(r[12]);
        let clean = num(r[1]) > 0. && num(r[2]) == 0.;
        assert_eq!(r[11] == "true", clean);
        near(num(r[5]), num(r[6]));
        near(lag, (u - num(r[5])) / 2.);
        if clean {
            supported += 1;
            let prediction = num(r[13]);
            near(prediction, (num(r[10]) - num(r[5])) / 2.);
            assert!(prediction * lag > 0. && (prediction - lag).abs() < 1e-5);
            assert!((num(r[8]) - num(r[1])).abs() < 1e-5);
        } else {
            assert_eq!(r[13], "NA");
        }
        if u == 0.15625 {
            assert!(lag < 0. && num(r[3]) < u && num(r[4]) < u);
        }
    });
    assert_eq!(supported, 21);
    let (mut readings, mut mistakes, mut retained, mut survivors, mut false_wind) = (0, 0, 0, 0, 0);
    rows(root, "nulls", |r| {
        let stable = |i: usize| {
            r[i] != "NA"
                && r[i + 1] != "NA"
                && num(r[i]).abs() > 2. * (num(r[i]) - num(r[i + 1])).abs()
        };
        let v = num(r[0]);
        let lag = num(r[10]);
        near((v - num(r[4])) / 2., lag);
        assert_eq!(stable(7), r[9] == "true");
        assert_eq!(stable(11), r[13] == "true");
        if v == 0. && stable(7) {
            false_wind += 1
        }
        if r[11] != "NA" {
            readings += 1;
            near((num(r[7]) - num(r[4])) / 2., num(r[11]));
            let wrong = num(r[11]) * lag < 0.;
            mistakes += usize::from(wrong);
            if stable(11) {
                retained += 1;
                survivors += usize::from(wrong);
            }
        }
    });
    assert_eq!(
        (readings, mistakes, retained, survivors, false_wind),
        (54, 5, 25, 1, 1)
    );
    println!("Clock, work, pressure, causal order, copying, heat and local pairing passed");
}

fn main() -> ExitCode {
    let result = compare_tables::check("shuttle", TABLES, compare);
    if result == ExitCode::SUCCESS {
        let fresh = env::args_os().nth(1).unwrap();
        check(Path::new(&fresh))
    }
    result
}
