#![forbid(unsafe_code)]
//! Check the archive without linking any simulator code.
mod compare_tables;
use std::{collections::BTreeMap, env, fs, path::Path, process::ExitCode};
const FILES: &[(&str, usize)] = &[
    ("afterglow", 1536),
    ("audit", 155),
    ("catch", 24),
    ("dark-gain", 130),
    ("dark-grid", 1728),
    ("dark", 192),
    ("ebb", 50),
    ("flow", 3840),
    ("jobs", 504),
    ("limit", 6),
    ("materials", 800),
    ("motion", 1280),
    ("perturb", 285),
    ("posts", 150),
    ("projection", 1420),
    ("replay", 25),
    ("reversal", 1728),
    ("scan", 1080),
    ("selection", 600),
    ("stress", 4),
    ("visible", 120),
];
const JOB: f64 = 1. / 128.;
const STROKE: f64 = 0.375;
const COST: f64 = 0.0095;
const MARGIN: f64 = 1e-5;

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    if a.is_empty()
        || b.is_empty()
        || [a, b]
            .iter()
            .any(|v| v.parse::<f64>().is_ok_and(|x| !x.is_finite()))
    {
        return Err("invalid data");
    }
    if a == b {
        return Ok(0.);
    }
    if !a.contains('.') || !b.contains('.') {
        return Err("different label, count, event or missing value");
    }
    let x = a.parse::<f64>().map_err(|_| "invalid reference")?;
    let y = b.parse::<f64>().map_err(|_| "invalid value")?;
    let tolerance = match (table, key) {
        ("stress", _) => 1e-5,
        (
            "visible" | "perturb",
            "angle_error" | "loss_error" | "contact_error" | "bill_error" | "peak" | "mismatch",
        ) => 1e-7,
        (_, "residual" | "ring_error" | "simulation_error") => 2e-10,
        _ => 1e-9,
    };
    let d = (x - y).abs();
    if d <= tolerance {
        Ok(d)
    } else {
        Err("outside numerical tolerance")
    }
}
type Row = BTreeMap<String, String>;
fn rows(root: &Path, name: &str) -> Vec<Row> {
    let data = fs::read_to_string(root.join(format!("{name}.csv"))).unwrap();
    let mut lines = data.lines();
    let keys = lines.next().unwrap().split(',');
    lines
        .map(|l| {
            keys.clone()
                .zip(l.split(','))
                .map(|(k, v)| (k.into(), v.into()))
                .collect()
        })
        .collect()
}
fn one<'a>(all: &'a [Row], pattern: &[(&str, &str)]) -> &'a Row {
    let mut it = all
        .iter()
        .filter(|r| pattern.iter().all(|&(k, v)| r[k] == v));
    let v = it
        .next()
        .unwrap_or_else(|| panic!("absent row {pattern:?}"));
    assert!(it.next().is_none(), "ambiguous row {pattern:?}");
    v
}
fn f(r: &Row, key: &str) -> f64 {
    let x: f64 = r[key]
        .parse()
        .unwrap_or_else(|_| panic!("expected a number at {key} {:?}", r[key]));
    assert!(x.is_finite());
    x
}
fn sum(r: &Row, keys: &str) -> f64 {
    keys.split_whitespace().map(|k| f(r, k)).sum()
}
fn near(x: f64, y: f64, eps: f64) {
    assert!((x - y).abs() < eps, "{x} != {y} at {eps}");
}
fn close(x: f64, y: f64) {
    near(x, y, 1e-10);
}
fn verdict(paid: f64, bound: f64) -> &'static str {
    if paid > STROKE + MARGIN {
        "yes"
    } else if bound < STROKE - MARGIN {
        "no"
    } else {
        "open"
    }
}
fn posts(root: &Path) -> Vec<Row> {
    let all = rows(root, "posts");
    for r in &all {
        close(sum(r, "left_in right_in"), sum(r, "stored spent"));
        close(
            f(r, "stored"),
            sum(r, "flight stub spin kinetic elastic stub_store held"),
        );
        close(
            f(r, "spent") + f(r, "caught"),
            sum(
                r,
                "shaft right_shaft waste left_dose right_dose seen stub_heat brake",
            ),
        );
        close(
            f(r, "incident"),
            sum(r, "removed kinetic elastic reflected"),
        );
        close(sum(r, "left_in removed"), sum(r, "shaft waste bill"));
        close(f(r, "right_in"), sum(r, "right_shaft right_bill"));
        close(f(r, "residual"), 0.);
        assert!(f(r, "peak") < 1e-8);
        assert_eq!(r["outcome"], verdict(f(r, "shaft"), f(r, "upper")));
        assert_eq!(f(r, "rows"), 16. * f(r, "n"));
        let blocked = r["closure"] == "-"
            && sum(r, "right_dose stored reserve") - f(r, "held") < COST - MARGIN;
        assert_eq!(r["blocked"] == "true", blocked);
        let locked = blocked
            || matches!(
                r["mode"].as_str(),
                "fixed" | "free" | "held" | "idle" | "heat"
            );
        let upper = sum(r, "shaft reserve") + if locked { 0. } else { f(r, "stored") };
        close(f(r, "upper"), upper);
        let uses = matches!(r["mode"].as_str(), "shaft" | "clutch");
        if uses {
            assert_eq!(r["outcome"], "yes");
            assert!(f(r, "closure") < f(r, "stroke"));
            assert!(f(r, "left_in") * STROKE / (STROKE + COST) + f(r, "reserve") < STROKE - MARGIN);
        } else {
            assert_eq!(r["outcome"], "no");
        }
        if r["mode"] == "idle" || (r["case"] == "quiet" && r["mode"] == "heat") {
            let other = one(
                &all,
                &[("case", &r["case"]), ("mode", "shaft"), ("n", &r["n"])],
            );
            assert_eq!(r["prefix"], r["rows"]);
            for k in [
                "incident",
                "reflected",
                "seen",
                "closure",
                "right_dose",
                "held",
                "caught",
                "removed",
            ] {
                assert_eq!(r[k], other[k]);
            }
        }
        if r["mode"] == "clutch" {
            assert_eq!(
                f(r, "prefix"),
                (f(r, "stroke") * f(r, "n")).ceil() + 1.25 * f(r, "n")
            );
        }
    }
    for r in rows(root, "limit") {
        near(f(&r, "closure"), f(&r, "old_closure"), 1. / f(&r, "n"));
        near(f(&r, "stroke"), f(&r, "old_stroke"), 2. / f(&r, "n"));
        near(f(&r, "shaft"), f(&r, "old_shaft"), MARGIN);
        assert!(f(&r, "source_max") < STROKE - MARGIN);
    }
    for r in rows(root, "materials") {
        close(f(&r, "incoming"), sum(&r, "reflected removed stored"));
        assert_eq!(r["outcome"], verdict(f(&r, "shaft"), f(&r, "upper")));
        close(f(&r, "residual"), 0.);
    }
    all
}
fn observation(root: &Path, all: &[Row]) {
    let read = rows(root, "visible");
    for r in &read {
        let n = f(r, "n");
        if r["case"] == "sounding" {
            assert_ne!(r["status"], "ok");
            continue;
        }
        if r["case"] != "tuned" {
            continue;
        }
        assert_eq!(r["status"], "ok");
        assert_eq!(f(r, "read"), 16. * n);
        for k in ["contact_error", "angle_error", "bill_error", "loss_error"] {
            assert!(f(r, k) < 1e-8);
        }
        let m = r["mode"].as_str();
        let claims = matches!(m, "shaft" | "clutch" | "idle");
        assert_eq!(r["change"] != "-", m == "clutch");
        for k in ["budget", "need", "paid"] {
            assert_eq!(r[k] != "-", claims);
        }
        if claims {
            let actual = one(
                all,
                &[
                    ("case", "tuned"),
                    ("mode", if m == "idle" { "shaft" } else { m }),
                    ("n", &r["n"]),
                ],
            );
            assert_eq!(f(r, "need"), (f(actual, "stroke") * n).ceil() + 1.5 * n);
            assert_eq!(r["budget"], r["need"]);
            assert!(f(r, "estimate") >= STROKE && f(r, "base") < STROKE - MARGIN);
            close(f(r, "base"), f(r, "control"));
            close(
                f(r, "truth"),
                f(r, if m == "idle" { "base" } else { "estimate" }),
            );
        }
    }
    for r in rows(root, "ebb") {
        assert_eq!(f(&r, "rows"), 16. * f(&r, "n"));
        assert_eq!(
            r["identical"] == "true",
            matches!(r["mode"].as_str(), "shaft" | "idle")
        );
        let fire = match r["rule"].as_str() {
            "change" => r["mode"] == "clutch",
            "echo" => r["mode"] != "held",
            _ => matches!(r["mode"].as_str(), "shaft" | "idle" | "clutch"),
        };
        let (wire, client) = match (fire, r["pitch"].as_str()) {
            (false, _) => ("T", "copy"),
            (true, "4") => ("T+W", "copy+duplicate"),
            _ => ("W+T", "original+wait"),
        };
        assert_eq!((r["wire"].as_str(), r["client"].as_str()), (wire, client));
    }
}
fn count(r: &Row) {
    let x = f(r, "work");
    let lo = ((x - MARGIN).max(0.) / JOB).floor();
    let hi = x + f(r, "live") + MARGIN;
    assert_eq!(f(r, "paid"), (x / JOB).floor());
    assert_eq!(r["bound"] != "-", hi < (lo + 1.) * JOB);
    if r["bound"] != "-" {
        assert_eq!(f(r, "bound"), lo);
    }
    assert_eq!(r["second"] != "-", x >= 2. * JOB);
}
fn jobs(root: &Path) -> Vec<Row> {
    let jobs = rows(root, "jobs");
    for r in &jobs {
        close(f(r, "input"), sum(r, "left right"));
        close(f(r, "input"), sum(r, "work live dump escape"));
        close(f(r, "live"), sum(r, "elastic kinetic spin outward inward"));
        close(f(r, "launch"), sum(r, "arrive outward"));
        close(f(r, "reflect"), sum(r, "back inward"));
        close(f(r, "arrive"), sum(r, "reflect work elastic kinetic"));
        close(f(r, "residual"), 0.);
        count(r);
        if !matches!(r["signs"].as_str(), "++" | "+-" | "-+" | "--") {
            continue;
        }
        let same = matches!(r["signs"].as_str(), "++" | "--");
        for k in ["left", "right"] {
            close(f(r, k), 0.5);
        }
        assert!(f(r, "first") < f(r, "return"));
        let two = match r["case"].as_str() {
            "flip" => {
                assert!(f(r, "first") < 3.125);
                same != matches!(r["mode"].as_str(), "dump" | "before")
            }
            "long" | "short" if r["mode"] == "back" => {
                assert!(f(r, "first") < 3.25);
                same == (r["case"] == "long")
            }
            _ => continue,
        };
        assert_eq!(r["bound"], if two { "2" } else { "1" });
    }
    for r in rows(root, "scan") {
        let fires = |rail: &str| f(&r, rail) >= 2. * JOB;
        let settled = |rail: &str| {
            fires(rail) || f(&r, rail) + f(&r, &format!("{rail}_live")) + MARGIN < 2. * JOB
        };
        let signal = match (fires("long"), fires("short")) {
            (true, true) => "both",
            (true, false) => "long",
            (false, true) => "short",
            (false, false) => "none",
        };
        assert_eq!(signal, r["signal"]);
        assert_eq!(settled("long") && settled("short"), r["settled"] == "true");
    }
    for r in rows(root, "catch") {
        let equal = matches!(r["signs"].as_str(), "++" | "--");
        assert_eq!(f(&r, "rows"), 12. * f(&r, "n"));
        let result = match (r["gap"].as_str(), r["gain"].as_str(), equal) {
            (_, "0.25", _) | ("3", _, true) => "none",
            ("2.5", _, false) => "short+long",
            ("1.5", _, _) | (_, _, true) => "long",
            _ => "short",
        };
        assert_eq!(r["signal"], result);
    }
    jobs
}
fn dark(root: &Path) -> Vec<Row> {
    let data = rows(root, "dark");
    for r in &data {
        let flip = r["case"] == "flip";
        let back = r["mode"] == "back";
        let same = matches!(r["signs"].as_str(), "++" | "--");
        close(f(r, "input"), sum(r, "work live dump escape shade"));
        close(f(r, "input"), 0.5 * (1. + f(r, "gain").powi(2)));
        close(
            sum(r, "elastic kinetic"),
            sum(r, "remaining work_in_dark glow"),
        );
        close(f(r, "passed"), if back { f(r, "glow") } else { 0. });
        close(
            f(r, "work_in_dark"),
            f(r, "glow") * if flip { 0.75 } else { 1. },
        );
        close(f(r, "ring_error"), 0.);
        assert!(f(r, "shade") > 0. && f(r, "glow") > 0.);
        assert!(f(r, "first") <= f(r, "start") && f(r, "start") < f(r, "stop"));
        count(r);
        if r["gain"] != "1" {
            assert_eq!(r["bound"], if back == same { "2" } else { "1" });
        }
    }
    let bins = rows(root, "afterglow");
    for mode in ["back", "dump"] {
        for signs in ["++", "+-"] {
            let r = one(
                &data,
                &[
                    ("n", "2048"),
                    ("case", "flip"),
                    ("gain", "1.28125"),
                    ("mode", mode),
                    ("signs", signs),
                ],
            );
            let mut admitted = 0.;
            for b in bins
                .iter()
                .filter(|b| b["mode"] == mode && b["signs"] == signs)
            {
                admitted += f(b, "admitted");
                if f(b, "t") - 1. / 32. >= f(r, "start") && f(b, "t") <= f(r, "stop") {
                    close(f(b, "incident"), 0.);
                }
                if f(b, "t") == 12. {
                    close(f(b, "work"), f(r, "work"));
                }
            }
            near(admitted, f(r, "passed"), 1e-9);
        }
    }
    data
}
fn integration(root: &Path, posts: &[Row], jobs: &[Row], dark: &[Row]) {
    for r in rows(root, "audit") {
        let mesh = f(&r, "n");
        let light = r["signs"] == "-";
        let key = [
            ("n", r["n"].as_str()),
            ("case", r["case"].as_str()),
            ("mode", r["mode"].as_str()),
        ];
        let m = if light {
            one(posts, &key)
        } else if r["case"] == "dark" {
            one(
                dark,
                &[
                    key[0],
                    key[2],
                    ("case", "flip"),
                    ("gain", "1.28125"),
                    ("signs", &r["signs"]),
                ],
            )
        } else {
            one(jobs, &[key[0], key[1], key[2], ("signs", &r["signs"])])
        };
        near(
            f(&r, "total"),
            f(m, if light { "shaft" } else { "work" }),
            if mesh >= 2048. { 5e-7 } else { 2e-5 },
        );
        for (k, y) in [
            ("first", if light { "closure" } else { "first" }),
            ("second", if light { "stroke" } else { "second" }),
        ] {
            if m[y] == "-" {
                assert_eq!(r[k], "-");
            } else {
                near(f(&r, k), f(m, y), if mesh >= 2048. { 2e-5 } else { 0.001 });
            }
        }
        assert!(f(&r, "defect") < 0.01);
    }
    for r in rows(root, "replay") {
        let p = matches!(r["mode"].as_str(), "shaft" | "idle" | "clutch");
        assert_eq!(r["paid"] != "0", p);
        assert_eq!(r["need"], "0");
        assert_eq!(r["budget"] != "0", p && f(&r, "n") >= 1024.);
        if f(&r, "n") >= 1024. {
            assert_eq!(r["change"] != "0", r["mode"] == "clutch");
        }
    }
}
fn searches(root: &Path) {
    for (name, count, winner) in [
        (
            "reversal",
            29,
            &[
                ("m", "0.0625"),
                ("k", "1"),
                ("d", "0.75"),
                ("flight", "0.75"),
                ("gap", "2.125"),
            ][..],
        ),
        (
            "selection",
            65,
            &[
                ("m", "0.125"),
                ("k", "0.25"),
                ("d", "2"),
                ("same_flight", "1.125000000000"),
                ("different_flight", "0.375000000000"),
            ][..],
        ),
        (
            "projection",
            574,
            &[
                ("grid", "joint"),
                ("inertia", "0.002"),
                ("drag", "0.1"),
                ("d", "12"),
            ][..],
        ),
    ] {
        let mut data = rows(root, name);
        data.retain(|r| r["score"] != "-");
        assert_eq!(data.len(), count);
        let best = data
            .iter()
            .max_by(|a, b| f(a, "score").total_cmp(&f(b, "score")))
            .unwrap();
        for &(k, v) in winner {
            assert_eq!(best[k], v);
        }
    }
    let mut grid = rows(root, "dark-grid");
    grid.retain(|r| r["same"] != "-");
    assert_eq!(grid.len(), 1326);
    assert_eq!(
        grid.iter()
            .filter(|r| f(r, "same").max(f(r, "different")) > 0.)
            .count(),
        32
    );
    assert!(grid
        .iter()
        .all(|r| f(r, "same").min(f(r, "different")) >= 0.));
    let data = rows(root, "dark-gain");
    for (case, gain, count) in [("flip", 1.28125, 20), ("second", 1.21875, 17)] {
        let a = data
            .iter()
            .filter(|r| r["case"] == case && r["score"] != "-");
        assert_eq!(a.clone().count(), count);
        let best = a
            .max_by(|x, y| f(x, "score").total_cmp(&f(y, "score")))
            .unwrap();
        close(f(best, "gain"), gain);
    }
}
fn main() -> ExitCode {
    let status = compare_tables::check("chime", FILES, compare);
    if status != ExitCode::SUCCESS {
        return status;
    }
    let arg = env::args_os().nth(1).unwrap();
    for root in [Path::new("docs/chime"), Path::new(&arg)] {
        let p = posts(root);
        observation(root, &p);
        let b = jobs(root);
        let d = dark(root);
        integration(root, &p, &b, &d);
        searches(root);
    }
    println!("Verified balances, counterfactuals, screens, readers, independent runs, processes and search winners");
    ExitCode::SUCCESS
}
