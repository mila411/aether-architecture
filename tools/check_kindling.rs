#![forbid(unsafe_code)]
//! No solver or classification functions from the experiment are linked.
mod compare_tables;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::ExitCode,
};
const FILES: &[(&str, usize)] = &[
    ("crossings", 2048),
    ("halfway", 720),
    ("endings", 255),
    ("turns", 792),
    ("waveform", 22528),
    ("thermal", 16),
    ("seams", 924),
    ("repeat", 27),
    ("calibrate", 27),
    ("reuse", 192),
    ("field", 1056),
    ("profile", 3264),
    ("grid", 192),
    ("paths", 3840),
    ("change", 128),
    ("scale", 80),
    ("isolate", 780),
    ("cutoffs", 258),
    ("breaks", 432),
    ("balance", 224),
    ("unequal", 720),
    ("services", 736),
    ("cadence", 2988),
    ("load", 3840),
    ("survey", 4320),
];

fn compare(_: &str, key: &str, a: &str, b: &str) -> Result<f64, &'static str> {
    // Only physical readings use exponent notation in this archive.
    let Ok(x) = a.parse::<f64>() else {
        return if a == b { Ok(0.) } else { Err("changed label") };
    };
    let y = b.parse::<f64>().map_err(|_| "not a number")?;
    if !x.is_finite() || !y.is_finite() {
        return Err("non-finite observation");
    }
    if !a.contains('e') {
        return if a == b {
            Ok(0.)
        } else {
            Err("changed setting or result")
        };
    }
    let d = (x - y).abs();
    let limit = if matches!(
        key,
        "error"
            | "max_error"
            | "min_entropy_step"
            | "max_bound_increase"
            | "max_dose_difference"
            | "worst_temperature_error"
    ) {
        if key != "worst_temperature_error" && (x.abs() > 1e-9 || y.abs() > 1e-9) {
            return Err("ledger outside tolerance");
        }
        1e-10
    } else {
        5e-9 * x.abs().max(y.abs()) + 1e-28
    };
    if d > limit {
        return Err("physical observation changed");
    }
    Ok(d)
}

type Row<'a> = BTreeMap<&'a str, &'a str>;
fn read(p: &Path, table: &str) -> String {
    fs::read_to_string(p.join(format!("{table}.csv"))).unwrap()
}
fn rows(buf: &str) -> Vec<Row<'_>> {
    let mut lines = buf.lines();
    let names = lines.next().unwrap().split(',');
    lines
        .map(|s| names.clone().zip(s.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    let x = r[k].parse::<f64>().unwrap();
    assert!(x.is_finite());
    x
}
fn count(r: &Row, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn yes(r: &Row, k: &str) -> bool {
    r[k].parse().unwrap()
}
fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 2e-10 * (1. + a.abs() + b.abs()),
        "{a} vs {b}"
    );
}
const T0: f64 = 1. / 1024.;
const ALPHA: f64 = 0.125;

fn measure_heat(p: &Path) {
    for r in rows(&read(p, "thermal")) {
        close(
            n(&r, "initial_heat") + n(&r, "incident"),
            n(&r, "radiated") + n(&r, "final_heat") + n(&r, "final_work") + n(&r, "final_motion"),
        );
        assert!(n(&r, "entropy_gain") >= -1e-10);
        assert!(n(&r, "initial_available") + 1e-10 >= n(&r, "radiated") + n(&r, "bound"));
        match r["case"] {
            "still" | "uniform" | "no_engine" | "no_exchange" | "no_pressure" => {
                assert_eq!(n(&r, "radiated"), 0.)
            }
            "absorbed" | "patch" | "negative" => {
                close(
                    n(&r, "first_charge"),
                    2. * 0.875 / 16. * ((T0 + 1.).sqrt() - T0.sqrt()).powi(2),
                );
                assert_eq!(count(&r, "peak_at"), 62);
                assert!((0.73769..0.73771).contains(&n(&r, "radiated")));
            }
            _ => (),
        }
    }
    for group in rows(&read(p, "profile")).chunks_exact(12) {
        let fresh = count(&group[0], "contact") == 1;
        let mut stock = 0.;
        for (i, r) in group.iter().enumerate() {
            assert_eq!(count(r, "bond"), i);
            assert!(n(r, "temperature") > 0. && n(r, "work") >= 0.);
            stock += n(r, "temperature")
                + n(r, "work")
                + n(r, "velocity").powi(2)
                + n(r, "strain").powi(2);
            if fresh {
                stock += n(r, "tap") / ALPHA;
            }
        }
        if fresh {
            close(stock, 1. + 12. * T0);
        }
    }
}

fn regions(mask: &str) -> usize {
    assert_eq!(mask.len(), 12);
    assert_eq!(mask.bytes().filter(|b| *b == b'1').count(), 6);
    let b = mask.as_bytes();
    (0..12)
        .filter(|i| b[*i] == b'1' && b[(*i + 11) % 12] == b'0')
        .count()
}
fn decision(t: f64, x: f64) -> usize {
    let q = 2. * ALPHA * 0.125 * 0.0003f64.powi(2) * ((t + 1. / 6.).sqrt() - t.sqrt()).powi(2);
    (x / q).round() as usize
}
fn boundaries(p: &Path) {
    let buf = read(p, "seams");
    let mut masks = BTreeSet::new();
    let mut hits = [0usize; 5];
    for r in rows(&buf) {
        assert!(masks.insert(r["mask"]));
        let k = regions(r["mask"]);
        assert_eq!(k, count(&r, "runs"));
        close(
            n(&r, "first_charge"),
            2. * k as f64 * (0.875 / 16.) * ((T0 + 1. / 6.).sqrt() - T0.sqrt()).powi(2),
        );
        assert_eq!(decision(T0, n(&r, "tap")), count(&r, "estimate"));
        for (h, name) in hits
            .iter_mut()
            .zip(["tap", "reverse", "stiffer", "low", "high"])
        {
            *h += usize::from(decision(T0, n(&r, name)) == k);
        }
    }
    assert_eq!(hits, [924, 924, 12, 12, 162]);
    let (mut learned, mut cold, mut limited) = (0, 0, 0);
    for r in rows(&read(p, "reuse")) {
        let balance = (count(&r, "round") - 1) as f64 - n(&r, "integral") / ALPHA;
        let inferred = T0 + balance / 12.;
        close(inferred, n(&r, "inferred"));
        let expected = regions(r["mask"]);
        let tap = n(&r, "tap");
        let answer = decision(inferred, tap);
        assert_eq!(answer, count(&r, "answer"));
        assert_eq!(decision(T0, tap), count(&r, "cold"));
        let dim = if tap >= 1e-10 { answer } else { 0 };
        assert_eq!(dim, count(&r, "limited"));
        learned += usize::from(answer == expected);
        cold += usize::from(decision(T0, tap) == expected);
        limited += usize::from(dim == expected);
    }
    assert_eq!((learned, cold, limited), (192, 24, 162));
    let a = read(p, "repeat");
    let b = read(p, "calibrate");
    for (old, new) in rows(&a).iter().zip(rows(&b)) {
        for k in ["path", "delay", "samples"] {
            assert_eq!(old[k], new[k]);
        }
        assert_eq!(old["correct"], new["original"]);
        if count(&new, "delay") >= 2048 {
            assert_eq!(new["correct"], "924");
            if old["path"] == "same" {
                assert_eq!(old["correct"], "0");
            }
        }
    }
}

fn periods(v: &[f64]) -> (usize, usize, usize) {
    let mut lit = Vec::new();
    for (i, x) in v.windows(2).enumerate() {
        if x[0] >= 1e-5 && x[1] >= 1e-5 {
            lit.push(i + 1);
        }
    }
    if lit.is_empty() {
        return (0, 0, 0);
    }
    (
        lit[0],
        lit.last().unwrap() + 1,
        1 + lit.windows(2).filter(|w| w[1] > w[0] + 1).count(),
    )
}
fn time_series(p: &Path) {
    let s = read(p, "paths");
    for run in rows(&s).chunks_exact(384) {
        let name = run[0]["case"];
        let mut curves: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::new());
        let initial = 36. * T0
            + match name {
                "still" => 0.,
                "first" | "relay" | "cut" | "late" => 1.,
                _ => 2.,
            };
        let mut previous = initial;
        for (index, lines) in run.chunks_exact(3).enumerate() {
            let mut energy = n(&lines[0], "flight") + n(&lines[0], "exports");
            let mut bound = n(&lines[0], "flight");
            for (i, r) in lines.iter().enumerate() {
                assert_eq!(
                    (r["case"], count(r, "line"), count(r, "block")),
                    (name, i, index + 1)
                );
                curves[i].push(n(r, "tap"));
                let mobile = n(r, "work") + n(r, "motion");
                energy += mobile + n(r, "heat");
                bound += mobile + n(r, "thermal_available");
            }
            close(energy, initial);
            close(bound, n(&lines[0], "bound"));
            let cost = bound + n(&lines[0], "exports");
            assert!(cost <= previous + 1e-10);
            previous = cost;
        }
        let v = curves.each_ref().map(|line| periods(line));
        match name {
            "relay" => assert_eq!(v, [(6, 13, 1), (14, 18, 1), (22, 23, 1)]),
            "first" => assert_eq!(v, [(1, 26, 1), (4, 29, 1), (10, 12, 1)]),
            "loss" => assert_eq!(v[2], (17, 19, 1)),
            "both" | "balanced" | "diffuse" | "still" => {
                assert_eq!(curves[2].iter().sum::<f64>(), 0.)
            }
            _ => (),
        }
    }
    let mut distinct = 0;
    for r in rows(&read(p, "field")) {
        let c = n(&r, "contrast");
        let t = T0 + 1. / 36.;
        close(
            n(&r, "bound"),
            36. * (t - (t * t - (c / 36.).powi(2)).sqrt()),
        );
        assert!(n(&r, "total") <= n(&r, "bound") + 1e-10);
        close(
            n(&r, "total"),
            n(&r, "tap0") + n(&r, "tap1") + n(&r, "tap2"),
        );
        assert_eq!(r["mismatch"], "0");
        let times = [
            count(&r, "first0"),
            count(&r, "first1"),
            count(&r, "first2"),
        ];
        let mut positive: Vec<_> = times
            .iter()
            .enumerate()
            .filter(|(_, t)| **t != 0)
            .map(|(i, v)| (*v, i as i32))
            .collect();
        positive.sort();
        let winner = match positive.as_slice() {
            [] => -1,
            [(t, _), (u, _), ..] if t == u => -2,
            _ => positive[0].1,
        };
        assert_eq!(winner, r["lead"].parse::<i32>().unwrap());
        if r["material"] == "relay" && c == 0.9 {
            distinct += usize::from(winner >= 0);
            assert!(count(&r, "all") > 0);
        }
    }
    assert_eq!(distinct, 20);
}

fn wave(p: &Path) {
    let points = read(p, "waveform");
    let measured = read(p, "turns");
    let turns = rows(&measured);
    for trace in rows(&points).chunks_exact(1024) {
        let (case, line, bond) = (trace[0]["case"], trace[0]["line"], trace[0]["bond"]);
        let sums: Vec<f64> = trace
            .chunks_exact(32)
            .map(|b| b.iter().map(|r| n(r, "tap")).sum())
            .collect();
        let mut recognized = [false; 32];
        for (i, x) in sums.windows(2).enumerate() {
            if x.iter().all(|a| *a >= 1e-5) {
                recognized[i] = true;
                recognized[i + 1] = true;
            }
        }
        let reference: Vec<_> = turns
            .iter()
            .filter(|r| r["case"] == case && r["line"] == line && yes(r, "selected"))
            .collect();
        assert_eq!(reference.len(), 3);
        for r in reference {
            assert!(yes(r, "maximum") && r["bond"] == bond);
            let mut changes = Vec::new();
            let mut current = 0;
            let mut last = None;
            let mut power = 0.;
            for (i, x) in trace.iter().enumerate() {
                assert_eq!(i + 1, count(x, "contact"));
                assert_eq!(recognized[i / 32], yes(x, "visible"));
                let v = n(x, "field");
                power += v * v;
                if !recognized[i / 32] {
                    if last.is_some() {
                        changes.push(current);
                    }
                    current = 0;
                    last = None;
                } else if v.abs() >= n(r, "level") {
                    if last == Some(v < 0.) {
                        current += 1;
                    }
                    last = Some(v > 0.);
                }
            }
            changes.push(current);
            close(power, n(r, "energy"));
            close(power, n(r, "positive") + n(r, "negative"));
            assert_eq!(count(r, "flips"), changes.iter().sum::<usize>());
            assert_eq!(
                count(r, "turns"),
                changes.iter().map(|n| n / 2).sum::<usize>()
            );
        }
    }
}
fn succession(p: &Path) {
    for file in ["grid", "scale", "change"] {
        let (mut pairs, mut strict) = (0, 0);
        for r in rows(&read(p, file)) {
            let a = count(&r, "last0");
            let b = count(&r, "last1");
            let ordered = a != 0 && count(&r, "first1") > a;
            let clean = ordered
                && b != 0
                && count(&r, "first2") > b
                && ["runs0", "runs1", "runs2"]
                    .iter()
                    .all(|k| count(&r, k) == 1)
                && ["censored0", "censored1", "censored2"]
                    .iter()
                    .all(|k| !yes(&r, k));
            assert_eq!(ordered, yes(&r, "second_after_first"));
            assert_eq!(clean, yes(&r, "strict"));
            pairs += usize::from(ordered);
            strict += usize::from(clean);
        }
        if file == "grid" {
            assert_eq!((pairs, strict), (16, 12));
        }
    }
    let mut covered = 0;
    for r in rows(&read(p, "unequal")) {
        let late = count(&r, "last0") < count(&r, "last1")
            && count(&r, "last1") < count(&r, "first2")
            && ["runs0", "runs1", "runs2"]
                .iter()
                .all(|k| count(&r, k) == 1);
        assert_eq!(yes(&r, "late"), late);
        if late {
            assert!(yes(&r, "early_enough") && !yes(&r, "censored"));
            assert_eq!(count(&r, "fork"), count(&r, "last0") * 32 + 8);
            for k in ["dark_after", "flat_after", "diffuse_loop_after"] {
                assert!(count(&r, k) > 0);
            }
            covered += 1;
        }
    }
    assert_eq!(covered, 50);
    let grid = read(p, "unequal");
    let all = rows(&grid);
    let eligible: Vec<_> = all
        .iter()
        .filter(|x| {
            count(x, "first2") > count(x, "last0").max(count(x, "last1"))
                && count(x, "last0").min(count(x, "last1")) > 0
        })
        .collect();
    assert_eq!(eligible.len(), 85);
    let mut earlier = 0;
    for (cases, b) in rows(&read(p, "endings")).chunks_exact(3).zip(eligible) {
        for (r, offset) in cases.iter().zip([-32, 0, 8]) {
            for k in [
                "exchange",
                "gain",
                "pressure",
                "saturation",
                "dose",
                "last0",
                "last1",
                "first2",
            ] {
                assert_eq!(r[k], b[k]);
            }
            assert_eq!(r["strict"], b["late"]);
            assert_eq!(n(r, "offset"), offset as f64);
            let fork = n(r, "last0").min(n(r, "last1")) * 32. + offset as f64;
            assert_eq!(fork, n(r, "fork"));
            assert_eq!(yes(r, "early_enough"), (n(b, "first2") - 1.) * 32. >= fork);
            assert!(
                n(r, "dark_first") > 0.
                    && n(r, "flat_first") == n(b, "first2")
                    && n(r, "discharged_first") == 0.
            );
            let excess = n(r, "dark_light") - n(r, "motion") - n(r, "thermal");
            assert!(excess > 0.00030 && excess <= n(r, "work") + 1e-10);
            if n(r, "dark_first") != n(b, "first2") {
                assert_eq!(
                    (offset, n(r, "dark_first"), n(b, "first2")),
                    (-32, 36., 37.)
                );
                earlier += 1;
            }
        }
    }
    assert_eq!(earlier, 1);
    let mut one = 0;
    for r in rows(&read(p, "breaks")) {
        assert_eq!(n(&r, "flat_tap"), 0.);
        match r["case"] {
            "intact" | "both" => assert_eq!(n(&r, "tap"), 0.),
            "one" => {
                let visible = count(&r, "first") != 0;
                assert_eq!(visible, count(&r, "from") <= 304);
                one += usize::from(visible);
                if visible {
                    assert_eq!(count(&r, "first_charge"), count(&r, "from") + 9);
                }
            }
            _ => (),
        }
    }
    assert_eq!(one, 77);
    for r in rows(&read(p, "isolate")) {
        let out = n(&r, "radiated");
        let w = n(&r, "work");
        let other = n(&r, "received") + n(&r, "pre_motion") + n(&r, "thermal");
        assert!(out <= w + other + 1e-10);
        if r["mode"] != "continue" {
            assert_eq!(n(&r, "received"), 0.);
        }
        if r["case"] == "relay" && r["contact"] == "416" {
            match r["mode"] {
                "isolate" => assert!(out > 0.09 && out > 900. * other),
                "quench" => assert!(w == 0. && out < 0.0011),
                _ => (),
            }
        }
    }
}

fn mask<'a>(r: &Row<'a>, key: &str) -> &'a [u8] {
    let m = r[key].strip_prefix('m').unwrap().as_bytes();
    assert!(m.len() == 128 && m.iter().all(|b| matches!(b, b'0' | b'1')));
    m
}

/// All records have one independent offer per block. Neither the optical
/// gate nor the endpoint times enter the test for adjacent sole workers.
fn adjacent(r: &Row) -> bool {
    let [a, b, c] = ["permit0", "permit1", "permit2"].map(|k| mask(r, k));
    let Some(t) = c.iter().position(|&x| x == b'1') else {
        return false;
    };
    t > 0 && a[t - 1] != b[t - 1] && !a[t..].contains(&b'1') && !b[t..].contains(&b'1')
}

fn halfway(p: &Path) {
    let cases = read(p, "halfway");
    let previous = read(p, "unequal");
    let mut forks = [0; 2];
    let mut early = [0; 2];
    let mut quiet = [0; 2];
    let mut grants = [0; 2];
    let mut dropped = [vec![], vec![]];
    let mut totals = [0; 7];
    for (i, (r, b)) in rows(&cases).into_iter().zip(rows(&previous)).enumerate() {
        for k in [
            "exchange",
            "gain",
            "pressure",
            "saturation",
            "dose",
            "last0",
            "last1",
            "first2",
            "censored",
        ] {
            assert_eq!(r[k], b[k]);
        }
        let [l, m, s] = ["last0", "last1", "first2"].map(|k| count(&r, k));
        let [a, d, c] = ["permit0", "permit1", "permit2"].map(|k| mask(&r, k));
        assert_eq!(c.contains(&b'1'), n(&r, "peak") >= 1e-5);
        totals[0] += usize::from(s > 0);
        if let Some(t) = c.iter().position(|&x| x == b'1') {
            let before = a[..t].contains(&b'1') || d[..t].contains(&b'1');
            let after = a[t..].contains(&b'1') || d[t..].contains(&b'1');
            let only = a[t] == b'0' && d[t] == b'0';
            let start = (0..128)
                .find(|&j| a[j] == b'1' || d[j] == b'1' || c[j] == b'1')
                .unwrap();
            let end = c.iter().rposition(|&x| x == b'1').unwrap();
            let seamless = (start..=end)
                .all(|j| [a[j], d[j], c[j]].iter().filter(|&&x| x == b'1').count() == 1);
            for (v, yes) in totals[1..].iter_mut().zip([
                true,
                before,
                only,
                before && !after,
                adjacent(&r),
                before && !after && seamless,
            ]) {
                *v += usize::from(yes);
            }
        }
        if l.min(m) == 0 || s <= l.min(m) {
            assert_eq!(r["fork"], "");
            continue;
        }
        let h = usize::from(s > l.max(m));
        forks[h] += 1;
        let fork = l.min(m) * 32 + 8;
        assert_eq!(count(&r, "fork"), fork);
        assert_eq!(yes(&r, "early_enough"), (s - 1) * 32 >= fork);
        early[h] += usize::from(yes(&r, "early_enough"));
        quiet[h] += usize::from(count(&r, "quenched_first") == 0);
        grants[h] += usize::from(c.contains(&b'1'));
        for (k, mode) in ["dark", "flat", "quenched"].iter().enumerate() {
            let replay = mask(&r, &format!("{mode}_permit"));
            assert_eq!(replay[..fork / 32], c[..fork / 32]);
            assert_eq!(
                replay.contains(&b'1'),
                n(&r, &format!("{mode}_peak")) >= 1e-5
            );
            if k == 2 {
                assert!(!replay.contains(&b'1'));
                continue;
            }
            assert_eq!(count(&r, &format!("{mode}_first")), s);
            if h == 1 {
                assert_eq!(replay, c);
            }
            if !replay.contains(&b'1') && c.contains(&b'1') {
                dropped[k].push(i + 1);
            }
        }
    }
    assert_eq!(totals, [395, 263, 263, 97, 96, 16, 0]);
    assert_eq!(
        (forks, early, quiet, grants),
        ([64, 85], [40, 81], [63, 85], [45, 67])
    );
    assert_eq!(dropped, [vec![406, 407], vec![406, 407, 586]]);
}

fn crossings(p: &Path) {
    let base = read(p, "halfway");
    let cases = rows(&base)
        .into_iter()
        .enumerate()
        .filter(|(_, r)| adjacent(r))
        .collect::<Vec<_>>();
    assert_eq!(cases.len(), 16);
    let mut offers = [0; 4];
    let mut follows = [0; 3];
    for ((setting, b), run) in cases
        .iter()
        .zip(rows(&read(p, "crossings")).chunks_exact(128))
    {
        let mut slots = [0; 3];
        let mut ledger = BTreeMap::new();
        let mut gates: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::new());
        let mut first = None;
        for (j, r) in run.iter().enumerate() {
            assert_eq!(count(r, "setting"), *setting + 1);
            for k in ["exchange", "gain", "pressure", "saturation", "dose"] {
                assert_eq!(r[k], b[k]);
            }
            let key = j + 1;
            assert_eq!((count(r, "at"), count(r, "key")), (32 * key, key));
            let mut fresh = 0usize;
            let mut conflict = 0;
            let states = r["state"].as_bytes();
            assert_eq!(states.len(), 3);
            for i in 0..3 {
                gates[i].push(n(r, &format!("tap{i}")));
                let accepts = n(r, &format!("charge{i}")) >= 1e-5;
                let granted = states[i] == b'1';
                assert_eq!(accepts, granted);
                assert_eq!(states[i], mask(b, &format!("permit{i}"))[j]);
                let result = count(r, &format!("result{i}"));
                let slot = count(r, &format!("ordinal{i}"));
                if granted {
                    if i == 2 && first.is_none() {
                        first = Some(j);
                    }
                    slots[i] += 1;
                    fresh += 1;
                    assert_eq!((slot, result), (slots[i], key * (key + 1) / 2));
                    conflict += usize::from(*ledger.entry(slot).or_insert(key) != key);
                } else {
                    assert_eq!((slot, result), (0, 0));
                }
            }
            assert_eq!(
                (
                    count(r, "fresh"),
                    count(r, "duplicate"),
                    count(r, "conflict")
                ),
                (fresh, fresh.saturating_sub(1), conflict)
            );
            offers[fresh] += 1;
            close(n(r, "paid"), slots.iter().sum::<usize>() as f64 * 1e-5);
        }
        let j = first.unwrap();
        assert_eq!(
            (run[j - 1]["state"], run[j]["state"], run[j]["conflict"]),
            ("010", "001", "1")
        );
        assert!(run[..j].iter().any(|r| count(r, "duplicate") > 0));
        let optical = gates.map(|g| periods(&g));
        assert_eq!(
            (optical[0].1, optical[1].1, optical[2].0),
            (count(b, "last0"), count(b, "last1"), count(b, "first2"))
        );
        assert!(optical[1].0 <= j + 1 && j < optical[1].1 && optical[1].2 == 1);
        follows[slots[2]] += 1;
    }
    assert_eq!(offers, [1897, 62, 89, 0]);
    assert_eq!(follows, [0, 8, 8]);
}

fn jobs(p: &Path) {
    let data = read(p, "services");
    for run in rows(&data).chunks_exact(32) {
        let mut known: [BTreeMap<usize, usize>; 3] = Default::default();
        let mut global = BTreeSet::new();
        let mut ordinals = BTreeMap::new();
        let mut work = 0;
        for (block, r) in run.iter().enumerate() {
            let key = count(r, "key");
            let at = (block + 1) * 32;
            assert_eq!(at, count(r, "at"));
            let (mut fresh, mut cached, mut duplicate, mut conflict) = (0, 0, 0, 0);
            assert_eq!(r["state"].len(), 3);
            for (i, state) in r["state"].bytes().enumerate() {
                let q = n(r, &format!("charge{i}"));
                let slot = count(r, &format!("ordinal{i}"));
                let result = count(r, &format!("result{i}"));
                match state {
                    b'1' => {
                        assert!(q >= 1e-5 && !known[i].contains_key(&key));
                        fresh += 1;
                        assert_eq!(slot, known[i].len() + 1);
                        known[i].insert(key, slot);
                        duplicate += usize::from(!global.insert(key));
                        conflict += usize::from(*ordinals.entry(slot).or_insert(key) != key);
                    }
                    b'c' => {
                        cached += 1;
                        assert_eq!(known[i][&key], slot);
                    }
                    b'-' | b'0' => {
                        if state == b'0' {
                            assert!(q < 1e-5 && !known[i].contains_key(&key));
                        }
                        assert_eq!((slot, result), (0, 0));
                        continue;
                    }
                    _ => panic!("unexpected effect"),
                }
                assert_eq!(result, key * (key + 1) / 2);
            }
            work += fresh;
            close(n(r, "paid"), work as f64 * 1e-5);
            assert_eq!(
                (fresh, cached, duplicate, conflict),
                (
                    count(r, "fresh"),
                    count(r, "cached"),
                    count(r, "duplicate"),
                    count(r, "conflict")
                )
            );
            if matches!(r["case"], "shutter" | "hidden" | "pause") {
                assert_eq!((count(r, "prefix1"), count(r, "prefix2")), (at, at));
            }
        }
        match run[0]["case"] {
            "relay" => assert_eq!(known.each_ref().map(BTreeMap::len), [7, 3, 1]),
            "retry" => assert_eq!((global.len(), work), (1, 3)),
            "unlit" | "early" => assert_eq!(work, 0),
            "tied" => assert_eq!(work, 3 * global.len()),
            _ => (),
        }
    }
    let mut count32 = 0;
    for r in rows(&read(p, "cadence")) {
        let a = count(&r, "first0") != 0
            && count(&r, "last0") < count(&r, "first1")
            && count(&r, "last1") < count(&r, "first2")
            && count(&r, "overlap") == 0;
        assert_eq!(yes(&r, "ordered"), a);
        if r["case"] == "relay" && n(&r, "price") == 1e-5 {
            assert!(!yes(&r, "continuous"));
            if r["period"] == "32" && a {
                count32 += 1;
            }
        }
    }
    assert_eq!(count32, 32);
}

fn returned(p: &Path) {
    let data = read(p, "survey");
    let cases = rows(&data);
    let blocks = read(p, "load");
    let mut total = 0;
    for run in rows(&blocks).chunks_exact(32 * 3) {
        let b = &run[0];
        let mut cost = 0.;
        let mut seen = [0; 3];
        let mut bands: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::new());
        for (index, lines) in run.chunks_exact(3).enumerate() {
            for (i, r) in lines.iter().enumerate() {
                assert_eq!(count(r, "line"), i);
                assert_eq!(count(r, "block"), index + 1);
                seen[i] += count(r, "jobs");
                cost += n(r, "price") * count(r, "jobs") as f64;
                bands[i].push(ALPHA * n(r, "radiated"));
            }
            close(cost, n(&lines[0], "paid"));
        }
        for i in 0..3 {
            let mut matches = cases.iter().filter(|r| {
                count(r, "line") == i
                    && ["path", "return", "price", "fraction", "load", "period"]
                        .iter()
                        .all(|k| r[*k] == b[*k])
            });
            let row = matches.next().unwrap();
            assert!(matches.next().is_none());
            assert_eq!(
                periods(&bands[i]),
                (count(row, "first"), count(row, "last"), count(row, "runs"))
            );
            assert_eq!(count(row, "grants"), seen[i]);
            close(n(row, "radiated"), bands[i].iter().sum::<f64>() / ALPHA);
        }
        if b["price"] == "0.005" && yes(b, "return") {
            match (b["path"], b["load"]) {
                ("forward", "fresh") => assert_eq!(seen, [55, 0, 0]),
                ("forward", "idle") => assert_eq!(seen, [0, 4, 0]),
                ("comb", "idle") => {
                    assert_eq!(seen, [0, 54, 0]);
                    assert_eq!(periods(&bands[2]), (17, 18, 1));
                }
                _ => (),
            }
        }
        total += 1;
    }
    assert_eq!(total, 40);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_changed_observations() {
        let rows = "gate,error,mask,power\ntrue,0.00e0,000000111111,1.2e-9\n";
        let ok = |s: &str| compare_tables::table(compare, "sample", 1, rows, s).is_ok();
        assert!(ok(rows));
        for (before, after) in [
            ("true", "false"),
            ("0.00e0", "0.1"),
            ("000000111111", "111111"),
            ("1.2e-9", "NaN"),
            ("1.2e-9", "1.21e-9"),
        ] {
            assert!(!ok(&rows.replace(before, after)));
        }
        assert!(!ok(&format!("{rows}{rows}")));
    }
}
fn main() -> ExitCode {
    let status = compare_tables::check("kindling", FILES, compare);
    if status == ExitCode::SUCCESS {
        let root = std::env::args_os().nth(1).unwrap();
        let p = Path::new(&root);
        wave(p);
        measure_heat(p);
        boundaries(p);
        time_series(p);
        succession(p);
        halfway(p);
        crossings(p);
        jobs(p);
        returned(p);
        println!("Independent checks passed for energy, signed waves, thermal boundaries, episodes, forks, process ledgers and returned light.");
    }
    status
}
