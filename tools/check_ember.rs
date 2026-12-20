#![forbid(unsafe_code)]
//! Independent calculation on the exported rows. No solver is linked.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("barrier", 120),
    ("birth", 162),
    ("charges", 99),
    ("circuit", 59),
    ("closed", 56),
    ("controls", 18),
    ("device", 31),
    ("dial", 255),
    ("donor", 640),
    ("evidence", 5068),
    ("feedback", 2816),
    ("handoff", 24),
    ("joint_orbits", 36736),
    ("joint_stays", 63),
    ("joint_tail", 196),
    ("joint_triples", 7),
    ("late", 14),
    ("light", 3200),
    ("onset", 85),
    ("orbits", 21221),
    ("pairs", 378),
    ("ports", 3060),
    ("schedules", 16),
    ("second", 14),
    ("services", 56),
    ("solo", 704),
    ("stays", 69),
    ("tail", 252),
    ("tap_delay", 120),
    ("trajectory", 512),
    ("triples", 9),
    ("tuning", 101),
    ("widths", 216),
];

fn compare(table: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    // Evidence channels are raw hexadecimal f64 words, including signed zero.
    if table == "evidence" || !x.contains('e') || x.parse::<f64>().is_err() {
        return if x == y {
            Ok(0.)
        } else {
            Err("different discrete outcome, control or optical word")
        };
    }
    let a = x.parse::<f64>().unwrap();
    let b = y.parse::<f64>().map_err(|_| "invalid number")?;
    if !a.is_finite() || !b.is_finite() {
        return Err("nonfinite reading");
    }
    let err = (a - b).abs();
    let bound = if matches!(key, "error" | "balance" | "source_error") {
        if !(0.0..=1e-7).contains(&a) || !(0.0..=1e-7).contains(&b) {
            return Err("ledger failed");
        }
        1e-7
    } else {
        5e-9 * a.abs().max(b.abs()) + 1e-260
    };
    if err > bound {
        Err("different physical reading")
    } else {
        Ok(err)
    }
}

type Row<'a> = BTreeMap<&'a str, &'a str>;
fn rows(s: &str) -> Vec<Row<'_>> {
    let mut lines = s.lines();
    let cols = lines.next().unwrap().split(',').collect::<Vec<_>>();
    lines
        .map(|l| {
            let r = cols.iter().copied().zip(l.split(',')).collect::<Row<'_>>();
            assert_eq!(r.len(), cols.len());
            r
        })
        .collect()
}
fn n(r: &Row<'_>, key: &str) -> f64 {
    let v = r[key].parse::<f64>().unwrap();
    assert!(v.is_finite());
    v
}
fn b(r: &Row<'_>, key: &str) -> bool {
    r[key].parse().unwrap()
}
fn choice(p: [f64; 3], small: bool, margin: f64) -> Option<usize> {
    let sign = if small { -1. } else { 1. };
    (0..3).find(|&i| (0..3).all(|j| i == j || sign * (p[i] - p[j]) > margin))
}
fn label(s: &str) -> Option<usize> {
    if s.is_empty() {
        None
    } else {
        Some(s.parse().unwrap())
    }
}
fn read(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(format!("{name}.csv"))).unwrap()
}

fn phase(root: &Path) {
    let grid = read(root, "pairs");
    let mut count = [0; 2];
    let points = rows(&grid);
    for r in &points {
        let span = n(r, "high") - n(r, "low");
        assert!((span - n(r, "excursion")).abs() < 1e-9);
        let bounded = b(r, "visible") && span <= 0.125;
        let credit = bounded && n(r, "free_excursion") >= 2.;
        assert_eq!(bounded, b(r, "bounded"));
        assert_eq!(credit, b(r, "credit"));
        count[0] += usize::from(bounded);
        count[1] += usize::from(credit);
    }
    assert_eq!(count, [128, 100]);
    for r in rows(&read(root, "schedules")) {
        assert_eq!((r["changed"], n(&r, "max_error")), ("0", 0.));
    }
    let optical = read(root, "birth");
    let mut born = 0;
    for r in rows(&optical) {
        if n(&r, "speed") == 0. {
            assert!(!b(&r, "visible") && r["first_a"] == "0" && r["first_b"] == "0");
        } else if b(&r, "one_inlet") {
            assert_eq!(r["first_b"] != "0", b(&r, "contact"));
            assert!(!b(&r, "credit"));
        } else if b(&r, "contact") {
            assert!(b(&r, "credit"));
            born += 1;
        }
    }
    assert_eq!(born, 48);
    let tune = read(root, "tuning");
    let scan = rows(&tune);
    let mut loss = f64::MAX;
    let mut best = None;
    for r in scan {
        let d = (n(&r, "frequency") - 1. / 30.).abs();
        if b(&r, "eligible") && d < loss {
            loss = d;
            best = Some(n(&r, "scale"));
        }
    }
    assert_eq!(best, Some(1.056));
}

fn orbits(root: &Path, prefix: &str) {
    let table = |name: &str| read(root, &format!("{prefix}{name}"));
    let data = table("orbits");
    let stays = table("stays");
    let historic = fs::read_to_string("docs/undertone/orbit.csv").unwrap();
    let mut old = historic.lines().skip(1);
    let mut tally = BTreeMap::new();
    let mut previous: Option<(&str, &str, Option<usize>)> = None;
    for r in rows(&data) {
        let key = (r["case"], r["stage"]);
        let p = ["p0", "p1", "p2"].map(|k| n(&r, k));
        let lead = choice(p, false, 3.2958984375e-8);
        let bright = p.iter().sum::<f64>() > 2.4e-5;
        assert_eq!(b(&r, "visible"), bright);
        assert_eq!(lead, label(r["leader"]));
        let now = lead.filter(|_| bright);
        let count = tally.entry(key).or_insert([0; 4]);
        count[0] += 1;
        count[1] += usize::from(bright);
        count[2] += usize::from(now.is_some());
        if let Some((name, stage, Some(last))) = previous {
            count[3] += usize::from(key == (name, stage) && now.is_some_and(|i| i != last));
        }
        previous = Some((key.0, key.1, now));
        if key == ("old", "fed") {
            let v = old.next().unwrap().split(',').collect::<Vec<_>>();
            assert_eq!(
                v[2].parse::<u64>().unwrap() + 65536,
                r["end"].parse::<u64>().unwrap()
            );
            for (i, x) in p.iter().enumerate() {
                assert!((v[i + 3].parse::<f64>().unwrap() - x).abs() < 1e-10);
            }
            assert_eq!(v[7], r["leader"]);
        }
    }
    if prefix.is_empty() {
        assert!(old.next().is_none());
    }
    for r in rows(&stays) {
        if r["width"] == "240" {
            let expect =
                ["windows", "visible", "clear", "changes"].map(|k| r[k].parse::<usize>().unwrap());
            assert_eq!(tally.remove(&(r["case"], r["stage"])), Some(expect));
        }
        if r["stage"] == "spent" {
            assert_eq!(r["returns"], "0");
        }
        if r["stage"] == "fed" {
            match r["case"] {
                "old" => assert_eq!(r["changes"], "43"),
                "matched" => assert_eq!(r["changes"], "49"),
                "long" | "symmetric" => assert_eq!(r["changes"], "0"),
                _ => {}
            }
        }
    }
    assert!(tally.is_empty());
    let mut prev = f64::INFINITY;
    for r in rows(&table("tail")) {
        let power = n(&r, "ring_mobile") + n(&r, "source_mobile");
        if r["after"] != "0" {
            assert!(power <= prev);
        }
        if r["after"] == "2048" {
            assert!(power < 1e-7 && n(&r, "ring_heat") > 1e-3);
        }
        prev = power;
    }
    for r in rows(&table("triples")) {
        assert!(n(&r, "first") <= n(&r, "last") && n(&r, "last") < n(&r, "last_port"));
        assert!(n(&r, "last_port") < n(&r, "below"));
        assert!(n(&r, "end") - n(&r, "last") == 32768.);
        assert!(
            (n(&r, "initial") + n(&r, "input") - n(&r, "exported") - n(&r, "stored")).abs() < 1e-7
        );
    }
}

fn handoff(root: &Path) {
    for file in ["handoff", "tap_delay"] {
        let table = read(root, file);
        let trials = rows(&table);
        for r in &trials {
            for (label, start, end, limit) in [
                ("parent_class", "parent_early", "parent_late", 0.8),
                ("child_class", "child_early", "child_late", 0.8),
                ("original_parent", "parent_early", "parent_late", 0.5),
                ("original_child", "child_early", "child_late", 0.5),
            ] {
                let (low, high) = if r["arms"] == "1" {
                    (0.2, 0.6)
                } else {
                    (-limit, limit)
                };
                let c = if n(r, start) < low && n(r, end) < low {
                    "-1"
                } else if n(r, start) > high && n(r, end) > high {
                    "1"
                } else {
                    "0"
                };
                assert_eq!(c, r[label]);
            }
        }
        if file == "tap_delay" {
            let mut successes = [0; 2];
            for pair in trials.chunks_exact(2) {
                let a = pair[0]["arms"].parse::<usize>().unwrap() - 1;
                if pair[0]["original_child"] == "1" && pair[1]["original_child"] == "-1" {
                    successes[a] += 1;
                }
            }
            assert_eq!(successes, [13, 12]);
        }
    }
}

fn dial(root: &Path) {
    let data = read(root, "dial");
    let t = rows(&data);
    let predict = |r: &Row<'_>, rule: usize| {
        choice(["r0", "r1", "r2"].map(|k| n(r, k)), rule >= 3, 3e-8).map(|j| (j + rule) % 3)
    };
    let mut best = 0;
    let mut high = 0;
    for rule in 0..6 {
        let s = t
            .iter()
            .filter(|r| {
                r["case"] == "balanced"
                    && r["after"] == "4096"
                    && n(r, "index") < 12.
                    && label(r["position"]).is_some()
                    && predict(r, rule) == label(r["position"])
            })
            .count();
        if s > high {
            best = rule;
            high = s;
        }
    }
    assert_eq!((best, high), (1, 9));
    let mut hits = [0; 2];
    for r in t {
        let pos = choice(["p0", "p1", "p2"].map(|k| n(&r, k)), false, 3.2958984375e-8);
        assert_eq!(label(r["position"]), pos);
        assert_eq!(label(r["rule"]), Some(best));
        let p = predict(&r, best);
        assert!(n(&r, "mobile") < 1e-7);
        assert_eq!(p, label(r["prediction"]));
        if n(&r, "index") >= 12. && r["after"] == "4096" && p.is_some() && p == pos {
            hits[usize::from(r["case"] == "unequal")] += 1;
        }
    }
    assert_eq!(hits, [8, 1]);
}

fn work(root: &Path) {
    let mut pass = 0;
    for r in rows(&read(root, "barrier")) {
        let meets = n(&r, "intact_free") < 1e-5
            && n(&r, "intact_total") < 0.1
            && n(&r, "cut_free") > 0.1
            && n(&r, "cut_work") >= 0.5;
        assert_eq!(b(&r, "passes"), meets);
        pass += usize::from(meets);
    }
    assert_eq!(pass, 8);
    for r in rows(&read(root, "charges")) {
        let d = (n(&r, "spent_a") - n(&r, "spent_b")).abs();
        assert_eq!(n(&r, "gap"), d);
        assert_eq!(r["woke"] == "0", n(&r, "offset").abs() <= 3. / 32.);
    }
    for r in rows(&read(root, "circuit")) {
        assert!((n(&r, "initial") - n(&r, "exports") - n(&r, "stored")).abs() < 1e-7);
        assert_eq!(
            b(&r, "bounded"),
            b(&r, "visible") && n(&r, "excursion") <= 0.125
        );
        if r["case"] == "base" {
            assert!(n(&r, "first_a") > n(&r, "first_b"));
            assert!(
                n(&r, "after_input") < 1e-12
                    && n(&r, "after_glow") > 4.
                    && n(&r, "after_work") > 12.
            );
        }
        if r["case"] == "cut" {
            assert!(n(&r, "after_glow") < 1e-10 && n(&r, "after_work") == 0.);
        }
    }
    for r in rows(&read(root, "donor")) {
        let retained = n(&r, "late_glow") > 0.05;
        assert_eq!(retained, b(&r, "retained"));
        if r["case"] == "active" {
            match (r["scale"], r["transmission"]) {
                ("1", "1") => assert!(!retained),
                ("1.056", "0.5") => assert!(retained),
                _ => {}
            }
        }
    }
}

fn services(root: &Path) {
    for file in ["services", "closed"] {
        for r in rows(&read(root, file)) {
            for (gate, total) in [
                ("backup_turn", "turn_spends"),
                ("backup_glow", "glow_spends"),
            ] {
                assert_eq!(
                    u8::from(b(&r, "primary")) + u8::from(b(&r, gate)),
                    r[total].parse::<u8>().unwrap()
                );
            }
            if r["case"] == "shutter" {
                assert_eq!(r["death_prefix"], r["contacts"]);
            }
            if r["case"] == "app" {
                assert_eq!(r["healthy_prefix"], r["contacts"]);
            }
            if r["time"] == "8192" {
                let counts = (r["turn_spends"], r["glow_spends"]);
                match r["case"] {
                    "death" => assert_eq!(counts, ("1", "1")),
                    "shutter" => assert_eq!(counts, ("2", "2")),
                    "pause" => assert_eq!(counts, ("1", "2")),
                    "unborn" if file == "closed" => assert_eq!(counts, ("0", "0")),
                    _ => {}
                }
            }
        }
    }
    for file in ["second", "late"] {
        for r in rows(&read(root, file)) {
            if r["time"] == "71024" {
                assert_eq!(r["turn_spends"], "1");
                assert_eq!(r["glow_spends"] == "1", r["case"] == "fresh");
                if file == "second" {
                    assert!(n(&r, "equal_suffix") > 64000.);
                    assert_eq!(r["incident_differences"], "0");
                } else {
                    assert_eq!(r["incident_differences"], "65444");
                    assert!(n(&r, "max_difference") > 0.01);
                }
            }
        }
    }
}
fn main() -> ExitCode {
    let status = compare_tables::check("ember", FILES, compare);
    if status == ExitCode::SUCCESS {
        let root = std::env::args_os().nth(1).unwrap();
        let p = Path::new(&root);
        phase(p);
        orbits(p, "");
        orbits(p, "joint_");
        dial(p);
        handoff(p);
        work(p);
        services(p);
        println!("Independent tests passed for phase, preparation, energy, leading outlets, probe decoding and service effects.");
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn do_not_accept_a_changed_decision_or_an_extra_record() {
        let a = "case,dark,gate\nbase,1e-4,true\n";
        let check = |s: &str| compare_tables::table(compare, "test", 1, a, s);
        assert!(check(a).is_ok());
        for s in [
            a.replace("true", "false"),
            a.replace("1e-4", "NaN"),
            a.replace("1e-4", "1e-5"),
            format!("{a}{a}"),
        ] {
            assert!(check(&s).is_err());
        }
        assert!(compare("evidence", "dark", "0000000000000000", "8000000000000000").is_err());
        assert!(compare("test", "error", "1e-12", "2e-5").is_err());
    }
}
