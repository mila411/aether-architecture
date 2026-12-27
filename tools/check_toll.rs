#![forbid(unsafe_code)]
//! Verify the archived experiment without any link to the apparatus.
//! Run from the repository root with an independently generated directory.
mod compare_tables;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
    process::ExitCode,
};
const FILES: &[(&str, usize)] = &[
    ("alarm", 858),
    ("alias", 14),
    ("answers", 216),
    ("audit", 276),
    ("challenge", 130),
    ("chime", 90),
    ("histories", 280),
    ("inquiry", 194),
    ("leak", 420),
    ("light", 896),
    ("motion", 4608),
    ("observer", 48),
    ("orbit", 1280),
    ("pipes", 24),
    ("precision", 432),
    ("questions", 256),
    ("readout", 2688),
    ("recovery", 552),
    ("returns", 102),
    ("selection", 9636),
    ("shift", 1188),
    ("standby", 32),
    ("touch", 432),
    ("twins", 56),
    ("weak-audit", 168),
    ("wear", 576),
    ("windows", 456),
];
const LIFT: f64 = 5. / 512.;
const CASES: [&str; 3] = ["++", "-+", "--"];

fn compare(_: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if [x, y]
        .iter()
        .any(|s| s.is_empty() || s.parse::<f64>().is_ok_and(|f| !f.is_finite()))
    {
        return Err("invalid cell");
    }
    if x == y {
        return Ok(0.);
    }
    if !(x.contains('.') && y.contains('.')) {
        return Err("changed integer, event or label");
    }
    let a = x.parse::<f64>().map_err(|_| "bad reference")?;
    let b = y.parse::<f64>().map_err(|_| "bad value")?;
    let tol = match key {
        "gap" | "phase" | "n" | "start" | "amp" | "amplitude" | "switch" | "span" | "gain"
        | "length" | "phase_a" | "phase_b" | "delay" | "prior" | "lap" => 0.,
        "residual" | "error" | "defect" | "replay_error" => 1e-10,
        _ => 1e-9,
    };
    if (a - b).abs() > tol {
        Err("outside tolerance")
    } else {
        Ok((a - b).abs())
    }
}
type Row = BTreeMap<String, String>;
fn table(dir: &Path, name: &str) -> Vec<Row> {
    let csv = fs::read_to_string(dir.join(format!("{name}.csv"))).unwrap();
    let mut it = csv.lines();
    let keys = it.next().unwrap().split(',');
    let mut seen = BTreeSet::new();
    it.map(|l| {
        assert!(seen.insert(l), "duplicate {name} row");
        let row: Row = keys
            .clone()
            .zip(l.split(','))
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect();
        if row.contains_key("residual") {
            assert!(f(&row, "residual").abs() < 1e-9);
        }
        row
    })
    .collect()
}
fn f(r: &Row, k: &str) -> f64 {
    let x: f64 = r[k]
        .parse()
        .unwrap_or_else(|_| panic!("number required for {k}"));
    assert!(x.is_finite());
    x
}
fn sum(r: &Row, s: &str) -> f64 {
    s.split_whitespace().map(|k| f(r, k)).sum()
}
fn same(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "{a} vs {b}");
}
fn one<'a>(t: &'a [Row], p: &[(&str, &str)]) -> &'a Row {
    let mut found = t.iter().filter(|r| p.iter().all(|&(k, v)| r[k] == v));
    let a = found.next().unwrap_or_else(|| panic!("missing {p:?}"));
    assert!(found.next().is_none(), "ambiguous {p:?}");
    a
}

fn loads(dir: &Path) {
    let mut finished = BTreeSet::new();
    for r in table(dir, "chime") {
        same(
            f(&r, "input"),
            sum(&r, "escape drag impact seat spread live"),
        );
        assert_eq!(r["hits"], "0");
        assert!(f(&r, "peak") < 1. / 16.);
        same(f(&r, "lower"), 1. / 128.);
        if r["bounded"] == "true" {
            assert!(f(&r, "live") + 1e-10 < f(&r, "lower"));
            assert!(finished.insert([
                r["n"].clone(),
                r["signs"].clone(),
                r["path"].clone(),
                r["facing"].clone()
            ]));
        }
        let old_two = matches!(r["signs"].as_str(), "++" | "--") == (r["path"] == "long");
        assert_eq!(r["old_count"] == "2", old_two);
    }
    assert_eq!(finished.len(), 48);
    for r in table(dir, "recovery") {
        let (force, k) = match r["spring"].as_str() {
            "preload" => (0.125, 1.),
            "linear" => (0., 1.),
            "free" => (0., 0.),
            _ => unreachable!(),
        };
        let x = f(&r, "x");
        same(
            f(&r, "stored"),
            force * x + 0.5 * (k * x * x + 0.125 * f(&r, "v").powi(2)),
        );
        same(f(&r, "input"), sum(&r, "spent escaped live"));
        if r["spring"] == "preload" && f(&r, "gap") >= 1.25 {
            assert_eq!((x, f(&r, "v")), (0., 0.));
            same(f(&r, "count"), 1. + f(&r, "fresh"));
        }
        if r["spring"] == "free" {
            assert_eq!(r["count"], "1");
        }
    }
    let t = table(dir, "returns");
    for r in &t {
        same(
            f(r, "input"),
            sum(r, "front die base far blocked spread live"),
        );
        assert_eq!(r["bound"] == "true", f(r, "live") + 1e-10 < LIFT);
        assert_eq!(r["second"] != "-", f(r, "count") >= 2.);
        if r["case"] == "all" {
            assert!(f(r, "first") < 0.25 && f(r, "seat") < 4. && f(r, "second") > 4.);
            assert_eq!((f(r, "at_return"), f(r, "speed")), (0., 0.));
            assert_eq!(r["cold_hits"], "1");
            same(f(r, "replay_error"), 0.);
        }
    }
    for (case, n) in [
        ("all", "2"),
        ("dump", "1"),
        ("reverse", "1"),
        ("before", "2"),
        ("impact", "1"),
        ("after", "1"),
        ("shut", "1"),
        ("absent", "1"),
        ("veto", "0"),
        ("early", "1"),
        ("late", "1"),
        ("wrong", "1"),
    ] {
        let r = one(&t, &[("n", "2048"), ("case", case)]);
        assert_eq!(r["count"], n);
        assert_eq!(r["bound"], "true");
        if matches!(case, "impact" | "after" | "shut") {
            assert!(f(r, "road") < LIFT);
        }
    }
    for r in table(dir, "alarm") {
        same(
            f(&r, "cost"),
            0.25 * ((21_f64 / 32.).powi(2) + f(&r, "amplitude").powi(2)),
        );
        assert!(f(&r, "live") < LIFT && r["bound"] == "true");
    }
    let motion = table(dir, "motion");
    for name in [
        "all", "dump", "before", "after", "absent", "veto", "early", "late", "wrong",
    ] {
        let group: Vec<_> = motion.iter().filter(|r| r["case"] == name).collect();
        assert_eq!(group.len(), 512);
        let a = one(&t, &[("n", "2048"), ("case", name)]);
        same(
            group.iter().filter(|r| f(r, "die") > 0.).count() as f64,
            f(a, "count"),
        );
        assert!((group.iter().map(|r| f(r, "die")).sum::<f64>() - f(a, "die")).abs() < 3e-9);
    }
}

fn observers(dir: &Path) {
    let t = table(dir, "observer");
    for r in &t {
        same(f(r, "source"), sum(r, "die heat spread back side_out"));
        same(sum(r, "before queues"), 0.);
    }
    let a = one(&t, &[("n", "2048"), ("history", "together")]);
    let b = one(&t, &[("n", "2048"), ("history", "opposed")]);
    same(f(a, "source"), f(b, "source"));
    assert_eq!((&a["useful"][..], &b["useful"][..]), ("1", "0"));
    assert!(f(a, "seat") < 2.375 && f(b, "seat") < 2.375);
    let different = f(b, "after_difference") - f(b, "first_difference");
    same(different, 2254.);
    let count: f64 = table(dir, "light").iter().map(|r| f(r, "change")).sum();
    same(count, different);
    for r in table(dir, "windows") {
        let first = 2. * f(&r, "flight");
        let after = first + different / 2048.;
        same(f(&r, "first"), first);
        same(f(&r, "after"), after);
        same(
            f(&r, "unequal"),
            (after - first.max(f(&r, "start"))).max(0.) * 2048.,
        );
        assert_eq!(r["unequal"] == "0", f(&r, "difference") == 0.);
    }
    for r in table(dir, "inquiry") {
        same(f(&r, "cost"), 0.25 * f(&r, "probe").powi(2));
        assert_eq!(r["unequal"], "0");
        same(f(&r, "rest"), 0.);
        assert_eq!(r["extra"] == "1", f(&r, "probe") >= 23. / 64.);
    }
    for r in table(dir, "alias") {
        same(
            1. + f(&r, "initial_energy"),
            sum(&r, "die seat spread returned"),
        );
        assert_eq!(r["hit"] != "-", f(&r, "initial_speed") > 0.);
        if f(&r, "initial_speed") < 0. {
            assert_eq!(r["unequal"] == "0", f(&r, "n") <= 128.);
        }
    }
    let standby = table(dir, "standby");
    for r in &standby {
        same(f(r, "records"), 2048. * (12. - f(r, "from")));
        if r["from"] == "4" {
            assert_eq!(r["same_bytes"], "true");
            assert_eq!(r["live"], "T-copy");
        }
    }
    for (name, total) in [("together", "2"), ("opposed", "1")] {
        let late = one(&standby, &[("history", name), ("from", "4")]);
        let early = one(&standby, &[("history", name), ("from", "2.375")]);
        assert_eq!(late["work"], total);
        assert_eq!(early["work"], "1");
    }
    for r in table(dir, "precision") {
        if r["scale"] == "0" {
            let y = one(&t, &[("n", &r["n"]), ("history", &r["history"])]);
            assert_eq!(y["word"], r["word"]);
        }
    }
}

fn memory(dir: &Path) {
    let t = table(dir, "answers");
    for r in &t {
        same(sum(r, "old query"), sum(r, "out loss next"));
        same(f(r, "query"), f(r, "span") * f(r, "amplitude").powi(2));
        assert_eq!(r["count"], r["edges"]);
        assert_eq!(r["again"], r["again_edges"]);
        assert_eq!(r["stable"], "true");
        assert!(f(r, "slack") > 1e-4 && f(r, "error") < 1e-10);
        let bit = CASES.iter().position(|&v| r["history"] == v).unwrap();
        let mask = if let Some(v) = r["probe"].strip_prefix("map") {
            v.parse::<usize>().unwrap()
        } else {
            assert!(f(r, "difference") > 0. && r["again"] == "0");
            [0, 1, 3, 2][r["probe"]
                .strip_prefix("delay")
                .unwrap()
                .parse::<usize>()
                .unwrap()]
        };
        assert_eq!(r["count"] == "1", mask & (1 << bit) != 0);
    }
    let mut visited = BTreeSet::new();
    let mut winners: [Option<Row>; 8] = Default::default();
    let mut counts = [0; 8];
    for row in table(dir, "selection") {
        assert!(visited.insert([
            row["phase"].clone(),
            row["span"].clone(),
            row["amplitude"].clone()
        ]));
        let mut k = 0;
        let mut min = f64::INFINITY;
        for (i, label) in ["hit", "miss", "cold"].iter().enumerate() {
            let score = f(&row, label);
            if score > 0. {
                k |= 1 << i;
            }
            min = min.min(score.abs());
        }
        same(min, f(&row, "margin"));
        same(k as f64, f(&row, "rule"));
        assert!(f(&row, "slack") > 1e-4 && row["stable"] == "true");
        counts[k] += 1;
        if winners[k].as_ref().is_none_or(|v| min > f(v, "margin")) {
            winners[k] = Some(row);
        }
    }
    assert_eq!(counts, [3397, 91, 53, 221, 73, 89, 29, 5683]);
    for (k, y) in winners.iter().enumerate() {
        let chosen = one(
            &t,
            &[
                ("n", "256"),
                ("history", "++"),
                ("probe", &format!("map{k}")),
            ],
        );
        for key in ["span", "amplitude", "phase"] {
            same(f(chosen, key), f(y.as_ref().unwrap(), key));
        }
    }
    let hist = table(dir, "histories");
    for r in &hist {
        same(f(r, "source"), 0.25 * f(r, "gain").powi(2));
        if f(r, "slack") > 0. && (f(r, "at_four"), f(r, "speed")) == (0., 0.) {
            assert_eq!(sum(r, "late_peak front difference seen_again"), 0.);
            same(f(r, "road"), f(r, "final"));
        }
    }
    for (i, word) in CASES.iter().enumerate() {
        let r = one(
            &hist,
            &[
                ("n", "2048"),
                ("side", "0.5"),
                ("gain", "0.4375"),
                ("history", word),
            ],
        );
        assert!(f(r, "slack") > 0.06 && f(r, "written") == if i == 0 { 1. } else { 0. });
        let a = one(&t, &[("n", "2048"), ("probe", "delay0"), ("history", word)]);
        same(f(a, "old"), f(r, "road"));
    }
    for r in table(dir, "orbit") {
        same(
            f(&r, "drive"),
            if f(&r, "t") > 0.25 {
                0.
            } else if r["case"].as_bytes()[usize::from(f(&r, "t") > 0.125)] == b'+' {
                7. / 16.
            } else {
                -7. / 16.
            },
        );
        assert!((f(&r, "incident") + 0.5 * sum(&r, "drive back")).abs() < 1e-8);
    }
    let traces = table(dir, "readout");
    for r in t
        .iter()
        .filter(|r| r["n"] == "2048" && r["probe"].starts_with("delay"))
    {
        let die = traces
            .iter()
            .filter(|z| z["phase"] == r["phase"] && z["history"] == r["history"])
            .map(|z| f(z, "die"))
            .sum::<f64>();
        same(die, f(r, "energy"));
    }
    for r in table(dir, "leak") {
        let g = if r["end"] == "clamp" {
            1.
        } else {
            let z = f(&r, "end");
            (z - 1.) / (z + 1.)
        };
        same(
            f(&r, "road"),
            f(&r, "original") * g.powi(2 * f(&r, "lap") as i32),
        );
        same(f(&r, "road"), f(&r, "expected"));
        assert!(r["rest"] == "true" && f(&r, "slack") > 0.);
    }
    for r in table(dir, "pipes") {
        let delay = f(&r, "delay") - 8.;
        let a = t
            .iter()
            .find(|x| {
                x["n"] == r["n"]
                    && x["history"] == r["history"]
                    && x["probe"].starts_with("delay")
                    && f(x, "phase") == delay
            })
            .unwrap();
        same(
            f(&r, "energy"),
            (7. / 16.) * (7. / 16.) / 4. + f(a, "query"),
        );
        let count = sum(a, "written count") as usize;
        assert_eq!(count, r["emissions"].matches("strike").count());
        assert_eq!(count, r["read"].matches("edge").count());
    }
}

fn cost(dir: &Path) {
    let q = table(dir, "questions");
    for r in &q {
        assert_eq!(r["rest"], "true");
        assert_eq!(r["first"], r["alone_a"]);
        assert_eq!(r["second"], r["edges"]);
        if r["end"] == "drain" {
            assert_eq!(sum(r, "road first second"), 0.);
        }
    }
    let r = one(
        &q,
        &[
            ("n", "2048"),
            ("history", "empty"),
            ("phase_a", "0.25"),
            ("phase_b", "0.65625"),
            ("end", "fixed"),
        ],
    );
    assert_eq!(sum(r, "alone_a alone_b first"), 0.);
    assert_eq!(r["second"], "1");
    let c = table(dir, "challenge");
    let g: Vec<_> = c
        .iter()
        .filter(|r| r["n"] == "2048" && r["hit"] == "1")
        .collect();
    assert_eq!(g.len(), 29);
    assert_eq!(g.iter().filter(|r| r["phase_a"] == "0").count(), 7);
    assert_eq!(g.iter().filter(|r| r["phase_b"] == "1").count(), 4);
    for r in table(dir, "touch") {
        same(f(&r, "cost"), 0.25 * f(&r, "amp").powi(2));
        assert_eq!(r["detected"] == "true", f(&r, "peak_speed") > 1. / 1024.);
    }
    let shift = table(dir, "shift");
    for r in &shift {
        let speed = f(r, "speed");
        assert_eq!(r["detected"] == "true", speed > 1. / 1024.);
        assert_eq!(f(r, "visible") > 0., speed > 1. / 1024.);
        assert_eq!(r["contact"], "0");
        let mut last = None;
        let (mut ticks, mut rises) = (0, 0);
        if r["intervals"] != "-" {
            for window in r["intervals"].split('_') {
                let (a, b) = window.split_once('-').unwrap();
                let a: usize = a.parse().unwrap();
                let b: usize = b.parse().unwrap();
                assert!(a < b && b <= 4 * r["n"].parse::<usize>().unwrap());
                if let Some(x) = last {
                    assert!(x < a);
                }
                ticks += b - a;
                rises += 1;
                last = Some(b);
            }
        }
        assert_eq!(ticks.to_string(), r["visible"]);
        assert_eq!(rises.to_string(), r["edges"]);
        assert_eq!(rises > 0, speed > 1. / 1024.);
        if r["history"] == "++" && r["phase"] == "0.625" {
            let prior = f(r, "prior");
            let split = if r["n"] == "128" { 7. } else { 6. };
            assert_eq!(
                rises,
                usize::from(prior >= 4.) + usize::from(prior >= split)
            );
        } else {
            assert!(rises <= 1);
        }
        same(f(r, "cost"), 1. / 4096.);
        if r["history"] != "++" {
            same(speed, 0.);
        } else if r["phase"] == "0.625" {
            assert_eq!(r["detected"] == "true", f(r, "prior") >= 4.);
        } else if r["prior"] == "32" {
            assert_eq!(r["detected"], "false");
        }
    }
    let mut ending = 0.;
    let mut count = 0;
    for r in table(dir, "wear") {
        same(sum(&r, "paid old"), sum(&r, "escaped loss new"));
        assert!(r["locked"] == "true" && r["die"] == "0");
        assert!((f(&r, "delta") - 0.25 * f(&r, "signal")).abs() < 1e-12);
        let prev = (f(&r, "lap") as usize - 1).to_string();
        let test = one(
            &shift,
            &[
                ("n", &r["n"]),
                ("history", &r["history"]),
                ("phase", "0.375"),
                ("prior", &prev),
            ],
        );
        same(f(&r, "peak_speed"), f(test, "speed"));
        if r["lap"] != "1" {
            same(ending, f(&r, "old"));
        }
        ending = f(&r, "new");
        if r["history"] == "++" && r["n"] == "2048" && r["detected"] == "true" {
            count += 1;
        }
    }
    assert_eq!(count, 13);
    for r in table(dir, "audit") {
        assert!(r["exact"] == r["rk"] && r["exact"] == r["fine"] && r["count"] == "same");
        assert!(
            sum(
                &r,
                "time_error die_error seat_error state_error light_error"
            ) < 1e-9
        );
        assert!(f(&r, "fine_time") < 0.0003 && f(&r, "fine_die") < 0.0001);
    }
    for r in table(dir, "weak-audit") {
        assert_eq!(r["blows"], "0");
        assert_eq!(r["rk_visible"] == "true", f(&r, "rk_edges") > 0.);
        if r["history"] == "++" && r["phase"] == "0.625" && r["prior"] == "32" {
            assert_eq!(r["rk_edges"], "2");
        }
        if r["n"] != "8192" {
            let rule = one(
                &shift,
                &[
                    ("n", &r["n"]),
                    ("history", &r["history"]),
                    ("prior", &r["prior"]),
                    ("phase", &r["phase"]),
                ],
            );
            same(f(rule, "speed"), f(&r, "rk_speed"));
            assert_eq!(r["visible"], r["rk_visible"]);
            assert_eq!(r["visible"], rule["detected"]);
            assert_eq!(r["rk_edges"], rule["edges"]);
        }
    }
}

fn twins(dir: &Path) {
    let data = table(dir, "twins");
    let lift = 1. / 1024. + 1. / 32768.;
    for n in [64, 128, 256, 512, 1024, 2048, 4096] {
        for load in ["matched", "weak", "opposite", "strong"] {
            let resolution = n.to_string();
            let get = |velocity| {
                one(
                    &data,
                    &[("n", &resolution), ("load", load), ("velocity", velocity)],
                )
            };
            let a = get("4");
            let b = get("-4");
            for r in [a, b] {
                same(
                    f(r, "initial"),
                    0.125 + 3. / 4096. + 0.5 * (3. / 512_f64).powi(2),
                );
                same(f(r, "input"), 1.);
                same(
                    sum(r, "initial input"),
                    sum(r, "front die base far spread live"),
                );
                assert!(r["bound"] == "true" && f(r, "live") + 1e-10 < lift);
                assert!(r["rk_count"] == r["blows"] && sum(r, "rk_time rk_die rk_light") < 1e-9);
                assert!(f(r, "seat") > 0. && f(r, "seat") < 1. / 128.);
                assert_eq!(r["late"] != "-", f(r, "late_energy") > 0.);
                assert_eq!(
                    r["late"] != "-",
                    f(r, "blows") > if r["early"] != "-" { 1. } else { 0. }
                );
                if r["late"] != "-" {
                    assert!(f(r, "late") > 4.);
                }
            }
            assert_eq!(a["unequal"], "0");
            assert!(f(a, "early") > 0. && f(a, "early") < f(a, "seat") && b["early"] == "-");
            if load == "matched" {
                assert_eq!((&a["blows"][..], &b["blows"][..]), ("1", "0"));
            }
            if load == "strong" {
                assert_eq!((&a["blows"][..], &b["blows"][..]), ("2", "1"));
            }
            if n <= 128 {
                let u = -3. * n as f64 / 512.;
                same(f(a, "first_back"), u + 8.);
                same(f(a, "first_side"), 2. * u);
                for k in [
                    "first_back",
                    "first_side",
                    "at_return",
                    "late",
                    "late_energy",
                    "front",
                    "peak",
                    "far",
                    "live",
                ] {
                    assert_eq!(a[k], b[k]);
                }
                same(sum(a, "base die spread"), sum(b, "base die spread"));
                assert!(f(a, "die") > f(b, "die") && f(a, "base") < f(b, "base"));
                assert!(
                    b["unequal"] == "0" && b["return_diff"] == "0" && f(b, "light_distance") == 0.
                );
                assert_eq!(b["late"] != "-", load == "strong");
                if load == "strong" {
                    same(f(b, "at_return"), (2. * u * 15. / 16.).powi(2) / n as f64);
                    assert!(f(b, "late") < 4.03);
                }
            } else {
                assert!(f(b, "unequal") > 0. && f(b, "light_distance") > 0.);
                assert_eq!(f(b, "return_diff") > 0., load != "matched");
                if load == "strong" {
                    assert_ne!(a["late"], b["late"]);
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let code = compare_tables::check("toll", FILES, compare);
    if code != ExitCode::SUCCESS {
        return code;
    }
    let p = env::args_os().nth(1).unwrap();
    let dir = Path::new(&p);
    loads(dir);
    observers(dir);
    memory(dir);
    cost(dir);
    twins(dir);
    println!("Toll · accounts, contacts, optical horizons, process actions, cavity, query selection, twin histories and audit agree");
    code
}
