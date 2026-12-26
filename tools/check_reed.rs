#![forbid(unsafe_code)]
//! Compare all records, then ask independent questions of the fresh
//! tables. This program has no dependency on either solver.
mod compare_tables;
use std::{collections::BTreeMap, env, fs, path::Path, process::ExitCode};
const TABLES: &[(&str, usize)] = &[
    ("setups", 23),
    ("trials", 92),
    ("ends", 184),
    ("balances", 128),
    ("bills", 184),
    ("film", 2313),
    ("path", 2289),
    ("transfer", 80),
    ("optics", 600),
    ("pressure", 240),
    ("copies", 16),
    ("heat", 180),
    ("probe", 18),
    ("processes", 144),
    ("medium", 70),
    ("screen", 220),
    ("openings", 1625),
];

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    if a.is_empty() || b.is_empty() {
        return Err("empty field");
    }
    if matches!(
        key,
        "n" | "tick"
            | "marks"
            | "samples"
            | "prefix"
            | "strips"
            | "bands"
            | "angles"
            | "different"
            | "values"
            | "share"
            | "fee"
            | "gap"
            | "f"
            | "case"
    ) || a == "NA"
        || b == "NA"
    {
        return (a == b).then_some(0.).ok_or("discrete value changed");
    }
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => {
            let d = (x - y).abs();
            let tol = match (table, key) {
                ("heat", "dark" | "thin_drift") => 2e-5,
                ("pressure", "linear_fit" | "prediction") => 2e-6,
                (_, "residual" | "exchange_error" | "overshoot") => 1e-9,
                _ => 2e-8,
            };
            (d <= tol).then_some(d).ok_or("numerical mismatch")
        }
        (Err(_), Err(_)) if a == b => Ok(0.),
        _ => Err("incompatible field"),
    }
}
type Row = BTreeMap<String, String>;
fn rows(dir: &Path, table: &str) -> Vec<Row> {
    let s = fs::read_to_string(dir.join(format!("{table}.csv"))).unwrap();
    let mut lines = s.lines();
    let names = lines.next().unwrap();
    lines
        .map(|s| {
            names
                .split(',')
                .zip(s.split(','))
                .map(|(x, y)| (x.into(), y.into()))
                .collect()
        })
        .collect()
}
fn at<'a>(table: &'a [Row], keys: &[(&str, &str)]) -> &'a Row {
    let mut q = table
        .iter()
        .filter(|r| keys.iter().all(|&(k, x)| r[k] == x));
    let row = q.next().expect("missing comparison");
    assert!(q.next().is_none(), "ambiguous comparison");
    row
}
fn v(r: &Row, k: &str) -> f64 {
    r[k].parse().unwrap_or_else(|_| panic!("invalid {k}"))
}
fn sum(r: &Row, keys: &[&str]) -> f64 {
    keys.iter().map(|k| v(r, k)).sum()
}
fn close(x: f64, y: f64, t: f64) {
    assert!((x - y).abs() < t, "{x} differs from {y} by more than {t}")
}
fn accounting(dir: &Path) {
    let trials = rows(dir, "trials");
    let balances = rows(dir, "balances");
    let setups = rows(dir, "setups");
    let ends = rows(dir, "ends");
    for t in &trials {
        let id = &t["case"];
        let n = &t["n"];
        let b = at(&setups, &[("case", id)]);
        let is_split = b["mount"] != "Shared";
        let mut supplied = 0.;
        for (i, k) in ["left", "right"].iter().enumerate() {
            let e = at(&ends, &[("case", id), ("n", n), ("hand", k)]);
            let far = at(
                &ends,
                &[("case", id), ("n", n), ("hand", ["right", "left"][i])],
            );
            assert_eq!(e["stroke"], t[*k]);
            assert!(
                v(e, "held") <= v(e, "caught") + 1e-12
                    && v(e, "reused") <= v(e, "delivered") + 1e-12
            );
            if e["there"] != "NA" {
                let sign = if i == 0 { 1. } else { -1. };
                close(
                    v(e, "there") - v(e, "stroke"),
                    1. + sign * v(b, "drift") + v(e, "extension"),
                    5e-10,
                );
                if v(e, "there") < 16. {
                    close(v(e, "there"), v(far, "travel"), 1e-7)
                }
                if v(b, "reflect") > 0. && v(e, "back") < 16. {
                    close(v(e, "back"), v(e, "echo"), 1e-7)
                }
            }
            if b["outlet"] == "shaft" {
                assert_eq!(e["paid"], "NA");
            }
            supplied += v(t, ["kept_l", "kept_r"][i]) * (1. + v(b, "fee") / 0.375) - v(e, "reused");
        }
        assert!(v(t, "residual") < 1e-9);
        if t["lag"] != "NA" {
            close(v(t, "lag"), v(t, "right") - v(t, "left"), 3e-11)
        }
        // A physical cut includes all terms, even beside a dark receipt.
        let mut count = 0;
        for a in balances.iter().filter(|a| a["case"] == *id && a["n"] == *n) {
            let paid = sum(a, &["clock", "report_l", "report_r", "return"]);
            close(paid, sum(a, &["elastic", "heat"]), 1e-9);
            let budget = if a["guide"] == "clock" {
                1.
            } else if is_split {
                supplied
            } else {
                1. + supplied
            };
            close(
                budget,
                sum(
                    a,
                    &[
                        "upstream",
                        "downstream",
                        "elastic",
                        "heat",
                        "kinetic",
                        "contacts",
                        "kept",
                        "spring",
                        "meters",
                    ],
                ),
                1e-9,
            );
            assert!(v(a, "min_gain") > 0. && v(a, "exchange_error") < 1e-11);
            count += 1;
        }
        assert_eq!(count, 1 + usize::from(is_split));
    }
    for b in rows(dir, "bills") {
        close(
            v(&b, "emitted"),
            sum(&b, &["upstream", "exchange", "downstream", "absorbed"]),
            1e-9,
        );
        close(v(&b, "emitted"), sum(&b, &["area_flying", "area"]), 1e-9);
    }
}
fn sequence(dir: &Path) {
    let trials = rows(dir, "trials");
    let medium = rows(dir, "medium");
    let transfer = rows(dir, "transfer");
    let processes = rows(dir, "processes");
    for n in ["256", "512", "1024", "2048"] {
        let get = |id: &str| at(&trials, &[("case", id), ("n", n)]);
        let held = get("held");
        let released = get("released");
        assert_eq!(held["left"], released["left"]);
        assert!(
            v(held, "left") < v(held, "energy_r") && v(held, "energy_r") - v(held, "left") < 0.25
        );
        assert!(v(released, "travel_r") - v(held, "travel_r") > 0.06);
        assert!(v(get("early"), "energy_r") < v(get("early"), "left"));
        let empty = get("empty");
        assert_eq!(empty["stroke_l"], "no");
        assert!(sum(empty, &["kept_l", "reserve"]) < 0.375 - 1e-5);
        for id in ["empty", "quiet", "short", "locked", "separate"] {
            assert_eq!(get(id)["left"], "NA")
        }
        assert_eq!(get("separate")["energy_r"], "NA");
        for id in ["loop", "enough"] {
            let r = get(id);
            assert_eq!(empty["energy_r"], r["energy_r"]);
            assert_eq!(empty["charge_at_energy"], r["charge_at_energy"]);
            assert!(
                v(r, "charge_at_energy") < 0.0095
                    && v(r, "energy_r") < v(r, "left")
                    && v(r, "left") < v(r, "travel_r")
            );
            let other = at(&medium, &[("case", id), ("n", n)]);
            for k in ["energy_r", "left", "travel_r"] {
                close(
                    v(r, k),
                    v(other, k),
                    if n == "2048" { 0.0003 } else { 0.01 },
                )
            }
        }
        assert!(v(get("fixed"), "lag") > 0.09 && v(get("shared"), "lag") < -0.09);
        assert_eq!(get("fixed")["lag"], get("pinned")["lag"]);
        assert_eq!(get("shared")["lag"], get("split")["lag"]);
        let mut previous = 16.;
        for r in transfer
            .iter()
            .filter(|r| r["n"] == n && r["stroke"] != "NA")
        {
            assert!(v(r, "stroke") < previous);
            previous = v(r, "stroke");
        }
    }
    let edge = |n| at(&transfer, &[("share", "0.00407"), ("n", n)]);
    assert_ne!(edge("512")["travel"], "NA");
    assert_eq!(edge("1024")["travel"], "NA");
    assert_ne!(
        at(&medium, &[("case", "edge"), ("n", "1024")])["travel_r"],
        "NA"
    );
    assert_eq!(
        at(&medium, &[("case", "edge"), ("n", "4096")])["travel_r"],
        "NA"
    );
    let event = |id: &str, k: &str| {
        at(
            &processes,
            &[
                ("case", id),
                ("hand", "right"),
                ("tick", "3"),
                ("adapter", k),
            ],
        )
    };
    assert_eq!(
        event("empty", "closure")["wire"],
        event("loop", "closure")["wire"]
    );
    assert_eq!(event("empty", "proof")["decision"], "copy");
    assert_eq!(event("loop", "proof")["decision"], "copy+duplicate");
}
fn readings(dir: &Path) {
    let optics = rows(dir, "optics");
    let fits = rows(dir, "pressure");
    let heat = rows(dir, "heat");
    for hand in ["left", "right"] {
        let pick = |id: &str| {
            at(
                &optics,
                &[
                    ("case", id),
                    ("n", "2048"),
                    ("hand", hand),
                    ("marks", "8192"),
                ],
            )
        };
        let wrong = pick("wrong");
        assert!(v(wrong, "legacy") > 0.006 && v(wrong, "lag") < -0.016);
        close(v(wrong, "corrected"), v(wrong, "lag"), 1e-7);
        for key in ["fixed", "pinned", "split", "shared", "near", "late", "mask"] {
            close(v(pick(key), "corrected"), v(pick(key), "lag"), 1e-7);
        }
        assert_eq!(pick("empty")["incident"], "NA");
        let b = at(
            &fits,
            &[
                ("case", "mask"),
                ("n", "2048"),
                ("marks", "8192"),
                ("hand", hand),
            ],
        );
        assert!(v(b, "linear_fit").abs() < 1e-5 && v(b, "prediction") < 0. && v(b, "lag") > 0.);
    }
    for t in rows(dir, "copies") {
        assert_eq!(t["values"], "10250");
        if t["case"] == "mask" {
            assert!(v(&t, "peak") < 1e-10 && v(&t, "heat_delta").abs() > 0.002);
            assert_eq!(t["different"], "0");
        } else {
            assert!(v(&t, "different") > 100.);
        }
    }
    let take = |id: &str, n: &str, f: &str| {
        at(
            &heat,
            &[("case", id), ("n", n), ("marks", "8192"), ("capture", f)],
        )
    };
    let near = take("near", "1024", "1");
    assert!(v(near, "local_lag") < 0. && v(near, "lag") > 0. && near["order"] == "true");
    assert_eq!(take("near", "4096", "1")["order"], "false");
    let still = take("still", "1024", "0.9");
    assert!(v(still, "nominal") > 0.03 && still["wind"] == "true");
    assert_eq!(take("still", "4096", "0.9")["wind"], "false");
    close(v(take("mask", "4096", "0.9"), "drift"), 0.375, 1e-5);
    let probe = rows(dir, "probe");
    for n in ["1024", "2048", "4096"] {
        for id in ["probe", "near", "late"] {
            let pick = |lit| at(&probe, &[("n", n), ("case", id), ("extra", lit)]);
            let (a, b) = (pick("false"), pick("true"));
            for col in ["pitch", "kept_at_pitch", "right", "prefix"] {
                assert_eq!(a[col], b[col]);
            }
            assert_eq!(v(a, "prefix"), (v(a, "pitch") * v(a, "n")).floor() + 1.);
            assert_eq!(b["lag"], take(id, n, "1")["lag"]);
            assert!(v(b, "kept_l") > v(a, "kept_l") + 0.09);
            assert_eq!(b["verdict"], "yes");
            if id == "probe" {
                assert!(v(a, "kept_l") + v(a, "reserve") + 1e-5 < 0.375);
                assert_eq!(a["verdict"], "no");
                assert_eq!(a["left"], "NA");
                assert_eq!(a["travel_r"], "NA");
                assert!(v(b, "right") < v(b, "pitch") && v(b, "pitch") < v(b, "left"));
                assert!(v(b, "travel_r") > v(b, "left"));
            } else {
                assert!(v(a, "travel_r") < v(a, "pitch"));
                assert_eq!(a["left"], b["left"]);
                assert_eq!(a["travel_r"], b["travel_r"]);
            }
        }
    }
}

fn projection(dir: &Path) {
    let screen = rows(dir, "screen");
    for x in &screen {
        close(
            sum(x, &["dump", "write", "read", "heat", "stored", "tail"]),
            v(x, "energy"),
            1e-10,
        );
        assert!(v(x, "erased").abs() < 1e-12);
        if matches!(x["spot"].as_str(), "Center" | "Clamp" | "Dump") {
            assert!(v(x, "mean").abs() < 1e-12)
        }
    }
    let pick = |spot: &str, gap: &str, f: &str| {
        at(
            &screen,
            &[
                ("spot", spot),
                ("gap", gap),
                ("f", f),
                ("bands", "65"),
                ("n", "256"),
                ("angles", "720"),
            ],
        )
    };
    let x = pick("Right", "1", "1");
    assert!(v(x, "mean") > 0.15 && v(pick("Right", "16", "1"), "mean") < 0.002);
    close(v(x, "mean"), -v(pick("Left", "1", "1"), "mean"), 1e-12);
    assert_eq!(pick("Center", "0.5", "4")["peak_deg"], "NA");

    // Reproject the archived phasors independently in transverse
    // wavenumber rather than the original angular coordinates.
    let data = rows(dir, "openings");
    let field = data
        .iter()
        .filter(|w| w["spot"] == "Right" && w["gap"] == "1")
        .map(|w| (v(w, "y"), v(w, "a_re"), v(w, "a_im")))
        .collect::<Vec<_>>();
    assert_eq!(field.len(), 65);
    let (mut sum, mut moment) = (0., 0.);
    for i in 0..4096 {
        let u = (2. * f64::from(i) + 1.) / 4096. - 1.;
        let k = u * std::f64::consts::TAU;
        let (mut real, mut imag) = (0., 0.);
        for &(y, r, j) in &field {
            let (s, c) = (k * y).sin_cos();
            real += r * c + j * s;
            imag += j * c - r * s;
        }
        let cell = k / field.len() as f64;
        let w = (1. - u * u).sqrt() * (real * real + imag * imag) * (cell.sin() / cell).powi(2);
        sum += w;
        moment += w * u;
    }
    close(moment / sum, v(x, "mean"), 1e-6);
}

fn main() -> ExitCode {
    let result = compare_tables::check("reed", TABLES, compare);
    if result == ExitCode::SUCCESS {
        let path = env::args_os().nth(1).unwrap();
        let dir = Path::new(&path);
        accounting(dir);
        sequence(dir);
        readings(dir);
        projection(dir);
        println!("Budgets, in-flight response, separate integration, readers, standby and angular spectrum passed");
    }
    result
}
