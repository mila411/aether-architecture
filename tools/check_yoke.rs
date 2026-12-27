#![forbid(unsafe_code)]
//! Standalone archive checks. Import neither Yoke nor the reference solver.
mod compare_tables;
use std::{collections::BTreeMap, env, fs, path::Path, process::ExitCode};
const FILES: &[(&str, usize)] = &[
    ("arms", 264),
    ("bearing_check", 18),
    ("bearings", 54),
    ("clamp", 10),
    ("costs", 102),
    ("film", 1152),
    ("fronts", 56),
    ("hands", 204),
    ("isolation", 96),
    ("isolated_check", 18),
    ("lags", 132),
    ("medium", 42),
    ("mirror", 18),
    ("motion", 2048),
    ("optics", 72),
    ("orders", 64),
    ("outlet", 16),
    ("prefix", 18),
    ("processes", 128),
    ("pump", 788),
    ("samples", 2313),
    ("setups", 17),
    ("teeth", 132),
    ("transfer", 108),
    ("trials", 102),
    ("turn", 132),
];

fn compare(table: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    if a.is_empty() || b.is_empty() {
        return Err("empty cell");
    }
    if matches!(
        key,
        "case"
            | "seed"
            | "n"
            | "sub"
            | "k"
            | "iterations"
            | "share"
            | "common"
            | "inertia"
            | "drag"
            | "tick"
            | "strips"
            | "lag"
            | "fraction_pi"
    ) || a == "NA"
        || b == "NA"
    {
        return (a == b).then_some(0.).ok_or("different mark");
    }
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => {
            let diff = (x - y).abs();
            let tolerance = match (table, key) {
                ("teeth", _) => 0.,
                ("pump", _) => 1e-10,
                (_, "residual" | "error" | "chord_error" | "work_error") => 1e-10,
                _ => 3e-8,
            };
            (diff <= tolerance)
                .then_some(diff)
                .ok_or("numerical mismatch")
        }
        (Err(_), Err(_)) if a == b => Ok(0.),
        _ => Err("invalid value or label"),
    }
}
type Row = BTreeMap<String, String>;
fn rows(dir: &Path, k: &str) -> Vec<Row> {
    let input = fs::read_to_string(dir.join(format!("{k}.csv"))).unwrap();
    let mut lines = input.lines();
    let names = lines.next().unwrap();
    lines
        .map(|s| {
            names
                .split(',')
                .zip(s.split(','))
                .map(|(a, b)| (a.into(), b.into()))
                .collect()
        })
        .collect()
}
fn find<'a>(v: &'a [Row], select: &[(&str, &str)]) -> &'a Row {
    let mut m = v.iter().filter(|r| select.iter().all(|&(k, x)| r[k] == x));
    let row = m.next().unwrap_or_else(|| panic!("missing {select:?}"));
    assert!(m.next().is_none(), "multiple matches for {select:?}");
    row
}
fn f(r: &Row, k: &str) -> f64 {
    r[k].parse::<f64>()
        .unwrap_or_else(|_| panic!("not numeric {k}"))
}
fn sum(r: &Row, ks: &str) -> f64 {
    ks.split_whitespace().map(|k| f(r, k)).sum()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol,
        "{a} differs from {b} by more than {tol}"
    );
}

fn balance(dir: &Path) {
    let hands = rows(dir, "hands");
    let setups = rows(dir, "setups");
    for a in rows(dir, "costs") {
        let key = a["case"].as_str();
        let n = a["n"].as_str();
        let rig = find(&setups, &[("case", key)]);
        let mut power = 1.;
        let mut load = 0.;
        for (hand, feed) in [("left", "feed_l"), ("right", "feed_r")] {
            let p = find(&hands, &[("case", key), ("n", n), ("side", hand)]);
            power += f(p, "drive");
            close(
                f(p, "shaft") + f(p, "sent"),
                f(p, "drive") + f(p, "recycled"),
                4e-11,
            );
            close(f(p, "sent") * 0.375, f(p, "shaft") * 0.0095, 2e-11);
            close(f(p, "recycled"), f(p, "reply") * f(rig, feed), 2e-11);
            load += sum(p, "shaft held dose reply") - sum(p, "caught recycled");
            match p["verdict"].as_str() {
                "yes" => assert!(p["stroke"] != "NA" && f(p, "shaft") > 0.37501),
                "no" => assert!(
                    p["stroke"] == "NA"
                        && f(rig, feed) == 0.
                        && f(p, "shaft") + f(&a, "reserve") < 0.37499
                ),
                "open" => {}
                _ => panic!("unknown work verdict"),
            }
        }
        close(power, f(&a, "injected"), 4e-11);
        close(load, sum(&a, "shaft springs absorbed"), 5e-11);
        close(power,sum(&a,"upstream in_spur downstream strain slide_heat spin brake clock clock_heat shaft springs absorbed"),1e-9);
        close(
            sum(&a, "slide_clock slide_bills slide_reply"),
            sum(&a, "strain slide_heat"),
            2e-11,
        );
        close(
            sum(&a, "joint_first joint_second joint_reply"),
            sum(&a, "brake spin"),
            2e-11,
        );
        assert!(f(&a, "upstream") > 0. && f(&a, "downstream") > 0.);
        assert_eq!(f(&a, "in_spur") > 0., rig["flight"] == "soft");
        for k in [
            "error",
            "overshoot",
            "work_error",
            "chord_error",
            "bridge_error",
        ] {
            close(f(&a, k), 0., 1e-9);
        }
    }
    for a in rows(dir, "fronts") {
        close(
            sum(&a, "in_l in_r") - sum(&a, "out_l out_r"),
            f(&a, "spring_work"),
            1e-11,
        );
        close(
            sum(&a, "spring_work report_work"),
            sum(&a, "brake spin"),
            1e-11,
        );
        if a["case"] == "one-percent" && a["n"] == "2048" {
            assert!(
                f(&a, "in_l") == 0.
                    && f(&a, "spring_work") > 0.018
                    && f(&a, "report_work") < -0.016
            );
        }
    }
    for r in rows(dir, "mirror") {
        assert_eq!(r["reverse"], "true");
        for k in ["angle", "speed", "local", "dates", "work"] {
            close(f(&r, k), 0., 1e-9);
        }
    }
}
fn receipts(dir: &Path) {
    let runs = rows(dir, "trials");
    let pick = |key| find(&runs, &[("case", key), ("n", "2048")]);
    let right = f(pick("empty"), "return_r");
    assert_eq!(pick("empty")["verdict"], "no");
    assert!(f(pick("empty"), "back_r") > 0.06);
    assert_eq!(pick("held")["stroke_l"], "NA");
    assert_eq!(pick("travel-empty")["verdict"], "no");
    assert!(f(pick("travel-empty"), "close_r") < 9.);
    assert_eq!(pick("reed-travel")["close_r"], "NA");
    assert!(f(pick("full"), "stroke_l") < right && right < f(pick("one-percent"), "stroke_l"));
    for r in rows(dir, "prefix") {
        let count = f(&r, "common");
        close(count / f(&r, "n"), f(&r, "first_difference"), 1e-10);
        assert!(f(&r, "return_r") < f(&r, "first_difference"));
        for s in ["stroke_first", "stroke_second"] {
            if r[s] != "NA" {
                assert!(f(&r, s) < f(&r, "first_difference"));
            }
        }
        if r["n"] == "2048" {
            assert_eq!(count, 22435.);
        }
    }
    let mut failures = 0;
    for a in rows(dir, "medium") {
        if a["coarse_residual"] != "NA" && f(&a, "coarse_residual").abs() > 1e-6 {
            failures += 1;
        }
        close(f(&a, "residual"), 0., 1e-6);
        let b = find(&runs, &[("case", &a["case"]), ("n", &a["n"])]);
        if a["case"] == "edge" {
            assert_eq!(b["verdict"], "open");
            assert_eq!(a["stroke_l"] == "NA", f(&a, "n") >= 512.);
            assert_eq!(b["stroke_l"] == "NA", f(&b, "n") >= 512.);
        }
        if a["n"] == "4096" {
            for k in [
                "close_l",
                "close_r",
                "stroke_l",
                "stroke_r",
                "return_r",
                "retained",
                "back_l",
                "back_r",
                "angle",
                "brake",
                "spring_work",
            ] {
                if a[k] == "NA" {
                    assert_eq!(b[k], "NA");
                } else {
                    close(
                        f(&a, k),
                        f(b, k),
                        if k == "stroke_l" { 0.002 } else { 0.0003 },
                    );
                }
            }
        }
    }
    assert_eq!(failures, 2);
    let process = rows(dir, "processes");
    for case in ["empty", "one-percent", "full", "reed-empty"] {
        let r = find(
            &process,
            &[
                ("case", case),
                ("side", "right"),
                ("adapter", "reply"),
                ("tick", "4"),
            ],
        );
        let (word, out) = if case == "reed-empty" {
            ("T", "copy")
        } else {
            ("WT", "original+wait")
        };
        assert_eq!(r["wire"], word);
        assert_eq!(r["decision"], out);
    }
}
fn optics(dir: &Path) {
    let rack = rows(dir, "teeth");
    let pumps = rows(dir, "pump");
    let trials = rows(dir, "optics");
    for s in ["plus", "minus", "fresh", "lock"] {
        let mut duration = 0.;
        let (mut old, mut spent, mut q) = (0., 0., 0.);
        for k in 0..=32 {
            let k = k.to_string();
            let r = find(&rack, &[("seed", s), ("k", &k)]);
            let bare = find(&rack, &[("seed", "lock"), ("k", &k)]);
            assert!(bare["position"] == r["position"] && bare["dose"] == r["dose"]);
            if k != "0" {
                duration += (f(r, "position") - old).powi(2) / (f(r, "dose") - spent);
            }
            old = f(r, "position");
            spent = f(r, "dose");
            q = f(r, "pilot") / 0.125;
        }
        let run = find(
            &trials,
            &[
                ("seed", s),
                ("pump", s),
                ("n", "256"),
                ("plan", "fit"),
                ("sub", "1"),
                ("pilot", "true"),
            ],
        );
        close(duration - q, f(run, "flight"), 1e-8);
        close(old / (0.5 * q), f(run, "ratio"), 1e-8);
        let mut launch = 0.;
        let mut energy = 0.;
        for p in pumps.iter().filter(|p| p["seed"] == s) {
            close(f(p, "q_start"), launch, 1e-10);
            assert!(f(p, "power") >= 0. && f(p, "width") > 0.);
            launch += f(p, "width");
            energy += f(p, "power") * f(p, "width");
        }
        close(launch, 0.5, 1e-11);
        close(energy, f(run, "pump_work"), 1e-10);
    }
    for a in trials {
        let pilot = a["pilot"] == "true";
        close(
            0.125 + f(&a, "pump_work") + if pilot { 1. / 128. } else { 0. },
            sum(&a, "slide bearing light_l light_r reference dump"),
            1e-10,
        );
        close(f(&a, "residual"), 0., 1e-10);
        assert!(f(&a, "bound") <= f(&a, "duration") + 2e-8);
        if a["plan"] == "fit" && a["sub"] == "1" && a["pump"] == a["seed"] && pilot {
            assert_eq!(a["same"], "true");
            assert!(f(&a, "field_error") < 1e-11 && f(&a, "after_error") > 0.05);
            close(f(&a, "flight"), f(&a, "inferred"), 1e-8);
            close(f(&a, "ratio"), f(&a, "conversion"), 1e-8);
        }
        if !pilot || a["pump"] != a["seed"] {
            assert_eq!(a["same"], "false");
        }
        if a["plan"] == "smooth" && a["n"] == "4096" {
            assert!(f(&a, "field_error") < 4e-5);
        }
    }
}
fn operations(dir: &Path) {
    for a in rows(dir, "clamp") {
        close(f(&a, "returned"), f(&a, "expected_return"), 1e-11);
        close(f(&a, "through"), f(&a, "expected_through"), 1e-11);
    }
    for group in ["arms", "orders", "turn", "lags"] {
        for a in rows(dir, group) {
            close(
                sum(&a, "in_l in_r"),
                sum(&a, "out_l out_r spin flight caught waste"),
                1e-10,
            );
            close(f(&a, "line"), sum(&a, "flight received"), 1e-11);
            close(
                f(&a, "dark_spin"),
                sum(&a, "dark_light dark_line spin"),
                1e-10,
            );
            close(f(&a, "error"), 0., 1e-10);
            assert_eq!(a["paid_at"] != "NA", f(&a, "received") >= 1. / 128.);
            if group == "arms" && a["lag"] == "0" {
                close(f(&a, "line"), 0., 1e-12);
            }
            if group == "arms" && a["lag"] == "0.75" {
                assert!(f(&a, "dark_light") > 0.003);
            }
        }
    }
    let programs = rows(dir, "orders");
    for r in rows(dir, "outlet") {
        let p = find(&programs, &[("program", &r["program"]), ("n", &r["n"])]);
        close(f(&r, "energy"), f(p, "received"), 1e-10);
        assert_eq!(r["work"] == "W", p["paid_at"] != "NA");
    }
    for key in [
        "AB", "BA", "locked", "gap", "erase", "primed", "cross", "single", "overlap",
    ] {
        let p = find(&programs, &[("program", key), ("n", "2048")]);
        assert_eq!(
            p["paid_at"] != "NA",
            matches!(key, "AB" | "gap" | "primed" | "single" | "overlap")
        );
    }
}

fn future(r: &Row, springs: &str, energy: bool) {
    let outside = f(r, "available") - f(r, springs);
    assert!(outside >= 0.);
    let blocked = energy
        && r["close_l"] == "NA"
        && r["close_r"] == "NA"
        && f(r, "dose_l").max(f(r, "dose_r")) + outside < 0.00949;
    assert_eq!(blocked, r["first_blocked"] == "true");
    close(
        f(r, "bound"),
        if blocked { outside } else { f(r, "available") },
        2e-11,
    );
}

fn bearings(dir: &Path) {
    let table = rows(dir, "bearings");
    let diagonal = rows(dir, "isolation");
    let other = rows(dir, "bearing_check");
    for n in ["512", "2048", "4096"] {
        let mut counts = [0; 3];
        let levels = [("0.01", "mute"), ("0.001", "light"), ("0.0001", "lighter")];
        for (i, case) in levels {
            for (d, _) in levels {
                let cell = |share| {
                    find(
                        &table,
                        &[("n", n), ("inertia", i), ("drag", d), ("share", share)],
                    )
                };
                let off = cell("0");
                let on = cell("1");
                for r in [off, on] {
                    let base = find(
                        &diagonal,
                        &[("case", case), ("n", n), ("share", &r["share"])],
                    );
                    // The older diagonal prints the drive to twelve decimals.
                    for k in ["drive_l", "drive_r"] {
                        close(f(r, k), f(base, k), 6e-13);
                    }
                    assert_eq!(r["bill_r"], base["bill_r"]);
                    if i == d {
                        for k in [
                            "close_r",
                            "stroke_l",
                            "kept",
                            "dose_l",
                            "dose_r",
                            "common",
                            "first_blocked",
                            "verdict",
                        ] {
                            assert_eq!(r[k], base[k]);
                        }
                    }
                    assert_eq!(
                        r["common"].parse::<usize>().unwrap(),
                        16 * n.parse::<usize>().unwrap() + 1
                    );
                    for k in [
                        "dose_l", "dose_r", "back_l", "back_r", "close_r", "return_r",
                    ] {
                        assert_eq!(r[k], off[k]);
                    }
                    close(
                        sum(r, "reserve upstream downstream spin held"),
                        f(r, "available"),
                        2e-11,
                    );
                    future(r, "held", true);
                    let recycled = f(r, "back_l") * f(r, "share");
                    close(sum(r,"drive_l drive_r"),sum(r,"upstream downstream spin brake held kept kept_r dose_l dose_r back_l back_r terminated")-recycled-f(r,"caught"),2e-11);
                    close(f(r, "drive_l") + recycled, sum(r, "kept terminated"), 2e-11);
                    close(f(r, "drive_r"), sum(r, "kept_r bill_r"), 2e-11);
                    close(f(r, "error"), 0., 1e-9);
                    if r["verdict"] == "yes" {
                        assert!(r["share"] == "1" && f(r, "kept") > 0.37501);
                        assert!(f(r, "front_payment") > 1e-5 && f(r, "close_r") < f(r, "stroke_l"));
                    } else {
                        assert_eq!(r["verdict"], "no");
                        assert_eq!(r["stroke_l"], "NA");
                        assert!(sum(r, "kept bound") < 0.37499);
                    }
                }
                assert_eq!(off["verdict"], "no");
                let blocked = on["first_blocked"] == "true";
                assert_eq!(blocked, on["close_r"] == "NA");
                assert_eq!(blocked, i == "0.01" || d == "0.01");
                counts[if blocked {
                    0
                } else if on["stroke_l"] == "NA" {
                    1
                } else {
                    2
                }] += 1;
                if n == "512" {
                    continue;
                }
                let b = find(
                    &other,
                    &[("n", n), ("inertia", i), ("drag", d), ("share", "1")],
                );
                close(f(b, "residual"), 0., 1e-6);
                for field in [
                    "close_r",
                    "stroke_l",
                    "retained",
                    "dose_l",
                    "dose_r",
                    "back_l",
                    "back_r",
                    "brake",
                    "spring_work",
                ] {
                    let k = if field == "retained" { "kept" } else { field };
                    assert_eq!(b[field] == "NA", on[k] == "NA");
                    if b[field] != "NA" {
                        let event = field == "stroke_l" || field == "close_r";
                        close(f(b, field), f(on, k), if event { 0.0002 } else { 2e-6 });
                    }
                }
            }
        }
        assert_eq!(counts, [5, 1, 3]);
    }
}

fn isolation(dir: &Path) {
    let r = rows(dir, "isolation");
    for a in &r {
        let n = a["n"].as_str();
        let base = find(&r, &[("case", "locked"), ("n", n), ("share", "0")]);
        for k in ["lamp_l", "lamp_r", "drive_l", "drive_r"] {
            assert_eq!(a[k], base[k]);
        }
        for k in ["clock_error", "post_error"] {
            close(f(a, k), 0., 1e-9);
        }
        close(
            sum(a, "upstream spur downstream strain spin springs reserve"),
            f(a, "available"),
            2e-11,
        );
        future(a, "springs", a["case"] != "light-travel");
        if a["left_blocked"] == "true" {
            assert!(f(a, "dose_l") + f(a, "bound") < 0.00949);
            assert_eq!(a["close_l"], "NA");
        }
        if a["case"] == "light" || a["case"] == "lighter" {
            assert_eq!(
                a["common"].parse::<usize>().unwrap(),
                16 * n.parse::<usize>().unwrap() + 1
            );
            assert_eq!(a["left_blocked"], "true");
            close(f(a, "released_l"), 0., 1e-12);
            close(f(a, "terminated"), f(a, "bill_l"), 1e-12);
            assert!(f(a, "dose_r") > 0.0095 && f(a, "joint_reply") > 0.);
            if a["case"] == "light" && a["share"] == "1" {
                assert_eq!(a["verdict"], "yes");
                assert!(f(a, "close_r") < f(a, "stroke_l") && f(a, "front_payment") > 1e-5);
            } else {
                assert_eq!(a["verdict"], "no");
                assert!(f(a, "kept") + f(a, "available") < 0.37499);
            }
        }
    }
    for a in rows(dir, "isolated_check") {
        let b = find(
            &r,
            &[("case", &a["case"]), ("n", &a["n"]), ("share", &a["share"])],
        );
        close(f(&a, "residual"), 0., 1e-6);
        for (x, y) in [
            ("close_r", "close_r"),
            ("stroke_l", "stroke_l"),
            ("retained", "kept"),
            ("dose_l", "dose_l"),
            ("dose_r", "dose_r"),
            ("back_l", "back_l"),
            ("back_r", "back_r"),
            ("brake", "brake"),
            ("spring_work", "joint_reply"),
        ] {
            assert_eq!(a[x] == "NA", b[y] == "NA");
            if a["n"] == "4096" && a[x] != "NA" {
                close(
                    f(&a, x),
                    f(b, y),
                    if x == "close_r" || x == "stroke_l" {
                        1e-4
                    } else {
                        2e-6
                    },
                );
            }
        }
    }
}

fn main() -> ExitCode {
    let result = compare_tables::check("yoke", FILES, compare);
    if result == ExitCode::SUCCESS {
        let path = env::args_os().nth(1).unwrap();
        let dir = Path::new(&path);
        balance(dir);
        receipts(dir);
        isolation(dir);
        bearings(dir);
        optics(dir);
        operations(dir);
        println!("Three-leg budgets, bearing sweep, independent solver, receipt order, blind racks, output load and waiting processes agree");
    }
    result
}
