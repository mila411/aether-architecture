#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("pulses", 287),
    ("ring", 324),
    ("histories", 42),
    ("timing", 2720),
    ("meeting", 32),
    ("margins", 744),
    ("engines", 552),
    ("gain", 257),
    ("inquiry", 1610),
    ("shoal", 924),
    ("atlas", 19677),
    ("lattice", 1008),
    ("fragments", 1024),
    ("background", 240),
    ("processes", 2375),
];

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(_name: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if x.is_empty() {
        return Err("missing field");
    }
    if matches!(k, "case" | "world" | "route") {
        return Ok(0.);
    }
    if let Ok(n) = y.parse::<f64>() {
        if !n.is_finite() {
            return Err("non-finite");
        }
        if matches!(k, "error" | "balance" | "mass_error") && !(0.0..1e-9).contains(&n) {
            return Err("energy drift");
        }
    } else {
        return Err("expected a number");
    }
    Ok(0.)
}

fn load(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(format!("{name}.csv"))).unwrap()
}
fn table(s: &str) -> Vec<Row<'_>> {
    let mut lines = s.lines();
    let names = lines.next().unwrap().split(',');
    lines
        .map(|line| names.clone().zip(line.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    let value = r
        .get(k)
        .unwrap_or_else(|| panic!("missing column {k}"))
        .parse::<f64>()
        .unwrap();
    assert!(value.is_finite());
    value
}
fn i(r: &Row, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 2e-10 * (1. + x.abs().max(y.abs())),
        "{x} != {y}"
    );
}
fn one<'a>(rows: &'a [Row], f: impl Fn(&Row) -> bool) -> &'a Row<'a> {
    let mut hits = rows.iter().filter(|r| f(r));
    let r = hits.next().unwrap();
    assert!(hits.next().is_none());
    r
}

fn sum(r: &Row, fields: &str) -> f64 {
    fields.split_whitespace().map(|k| n(r, k)).sum()
}

fn budget(root: &Path) {
    for file in ["ring", "pulses"] {
        let s = load(root, file);
        let rows = table(&s);
        for series in rows.chunks_exact(if file == "ring" { 81 } else { 41 }) {
            let mut stored = 0.;
            let mut payments = 0;
            for (t, r) in series.iter().enumerate() {
                assert_eq!(i(r, "t"), t);
                close(
                    stored + n(r, "input"),
                    sum(r, "reflected emitted work dump heat escaped energy"),
                );
                stored = n(r, "energy");
                payments += i(r, "effects");
                assert_eq!(i(r, "count"), payments);
                close(
                    n(r, "work"),
                    i(r, "effects") as f64 / if file == "ring" { 8. } else { 64. },
                );
                if file == "ring" && t > 0 {
                    assert_eq!(n(r, "input"), 0.)
                }
                if r["case"] == "twice" {
                    if (1..8).contains(&t) {
                        assert_eq!(i(r, "active"), 0)
                    }
                    assert_eq!(i(r, "effects"), usize::from(t == 8));
                    if t == 8 {
                        assert_eq!(i(r, "gap"), 7);
                        assert_eq!(i(r, "new"), 1);
                        assert_eq!(i(r, "earlier"), 0)
                    }
                }
            }
            if file == "ring" {
                let r = &series[8];
                assert_eq!(
                    payments,
                    match r["case"] {
                        "idle" => 0,
                        "return" => 2,
                        _ => 1,
                    }
                );
                assert_eq!(i(r, "effects"), usize::from(r["case"] == "return"));
                if r["case"] == "return" {
                    close(n(&series[0], "recoil"), 2.435);
                    assert_eq!(i(&series[6], "gap"), 5)
                }
            }
        }
    }
    for file in [
        "meeting", "margins", "lattice", "engines", "inquiry", "gain",
    ] {
        let s = load(root, file);
        for r in table(&s) {
            close(
                n(&r, "input"),
                sum(&r, "reflected emitted work dump heat escaped energy"),
            );
            let w = n(&r, "quantum");
            let count = if r.contains_key("count") {
                i(&r, "count")
            } else {
                ["first", "second", "repeat", "extra"]
                    .iter()
                    .map(|k| i(&r, k))
                    .sum()
            };
            close(n(&r, "work"), count as f64 * w);
            close(n(&r, "energy") / 4., n(&r, "ceiling"));
            if r.get("bound") != Some(&"-1") {
                assert!(n(&r, "ceiling") < w);
            }
        }
    }
}

// Reconstruct the two channels and the interior transport stencil using
// normal coordinates. Do not depend on Foam or its side-effect code.
fn atlas(root: &Path) {
    let s = load(root, "atlas");
    let data = table(&s);
    let mut arrivals = BTreeMap::new();
    for r in &data {
        let name = r["case"];
        let t = i(r, "t");
        let x = r["x"].parse::<i32>().unwrap();
        let a = n(r, "amplitude");
        let ring = matches!(name, "ring" | "dump");
        let odd = matches!(name, "twice" | "fixed" | "late" | "scatter");
        let (p, q) = (n(r, "right"), n(r, "left"));
        if t == 0 {
            assert_eq!([p, q], [0., 0.]);
        } else if ring || (-41..=49).contains(&x) {
            let fold = |z: i32| {
                if ring {
                    (z + 16).rem_euclid(32) - 16
                } else {
                    z
                }
            };
            let mut pred = [0.; 2];
            for (j, dx) in [-2, 2].into_iter().enumerate() {
                for (k, w) in [(-1, 0.125), (0, 0.75), (1, 0.125)] {
                    let m: &[f64; 2] = &arrivals[&(name, t - 1, fold(x + dx + k))];
                    pred[j] += w * m[j];
                }
            }
            if name == "scatter" && t == 4 && matches!(x, 4 | 6 | 8 | 10 | 12) {
                pred[0] = -pred[0]
            }
            close(p, pred[0]);
            close(q, pred[1]);
        }
        let h = a.signum() / 8.;
        let e = a * a;
        let v = ((1. - h * h * e) * (p + q) + 2. * h * e) / (1. + h * h * e);
        let u = p - q;
        let m = v * v + u * u;
        let z = if m == 0. { 0. } else { (v * v - u * u) / m };
        let (even, side) = (0.5 * z * v, 0.5 * z * u);
        close(n(r, "even"), even);
        close(n(r, "odd"), side);
        let potential = if odd {
            side * side
        } else {
            side * side + even * even
        };
        close(n(r, "offer"), potential);
        let cost = if odd {
            1. / 64.
        } else if ring {
            1. / 8.
        } else {
            9. / 64.
        };
        let paid = potential >= cost && !(name == "one" && x == 16);
        assert_eq!(i(r, "paid"), usize::from(paid));
        let recoil = if paid && !odd && name != "dump" {
            potential - cost
        } else {
            0.
        };
        close(n(r, "recoil"), recoil);
        let scale = if m == 0. {
            0.
        } else {
            0.5 * (1. - 0.5 * z * z + recoil / m).sqrt()
        };
        assert!(arrivals
            .insert((name, t, x), [(v + u) * scale, (v - u) * scale])
            .is_none());
    }
}

fn histories(root: &Path) {
    let s = load(root, "histories");
    let h = table(&s);
    let get = |k: &str| one(&h, |r| r["case"] == k);
    for (j, key) in ["first", "second", "third", "fourth"].iter().enumerate() {
        let r = get(key);
        assert_eq!(i(r, "starts"), j + 1);
        assert_eq!(i(r, "receptions"), j);
        assert_eq!(i(r, "virgin"), 1);
        assert_eq!(i(r, "paid"), usize::from(j != 0));
        if j > 0 {
            assert!(i(r, "gap") >= 2);
        }
    }
    let b = get("base");
    for key in [
        "clear_early",
        "packet",
        "follow",
        "seed",
        "mute_matched",
        "outside_three",
        "match_high",
        "dose_low",
    ] {
        let r = get(key);
        for k in ["right", "left", "even", "odd", "offer", "reflected", "paid"] {
            close(n(r, k), n(b, k));
        }
    }
    assert_eq!(i(get("seed"), "previous"), 0);
    assert_eq!(i(get("mute_matched"), "receptions"), 0);
    assert!(n(get("clear_early"), "removed") > 0.);
    for key in [
        "clear_now",
        "remove",
        "erase",
        "turn",
        "scatter",
        "cold",
        "fixed",
        "single",
    ] {
        assert_eq!(i(get(key), "paid"), 0)
    }
    for key in ["dose_low", "dose_high"] {
        let r = get(key);
        close(n(r, "input"), n(b, "input"));
        assert_eq!(i(r, "starts"), 3);
        assert_eq!(i(r, "gap"), 3);
        close(n(r, "right"), n(b, "right"));
    }
    assert_eq!(i(get("continuous"), "starts"), 1);
    assert!(i(get("continuous"), "actions") > 1);
    let s = load(root, "fragments");
    let f = table(&s);
    for (j, r) in f.iter().enumerate() {
        let m = i(r, "mask");
        assert_eq!(m, j % 512);
        close(n(r, "right"), n(r, "predicted"));
        close(n(r, "before"), sum(r, "after removed"));
        let pay = match r["case"] {
            "keep" => m & 16 != 0 && m & 40 != 0,
            "sign" => {
                assert_eq!(n(r, "removed"), 0.);
                matches!(m & 56, 0 | 56)
            }
            _ => panic!("unknown intervention"),
        };
        assert_eq!(i(r, "paid"), usize::from(pay));
        assert_eq!(i(r, "other"), 0);
    }
    let s = load(root, "background");
    let mut count = 0;
    let mut act = 0;
    for r in table(&s) {
        close(sum(&r, "initial input"), sum(&r, "spent energy"));
        assert_eq!(i(&r, "count"), i(&r, "other") + i(&r, "paid"));
        if i(&r, "first") == 1 && i(&r, "test") == 1 {
            if n(&r, "size") == 0. {
                assert_eq!(i(&r, "inactive"), 7);
                assert_eq!(i(&r, "gap"), 7);
            } else {
                count += 1;
                act += i(&r, "paid");
                assert_eq!(i(&r, "inactive"), 0);
                assert!(n(&r, "weakest") > 0.);
                assert_eq!(i(&r, "prior"), usize::from(r["case"] != "drift"));
                if r["case"] != "leak" {
                    assert_eq!(n(&r, "dark_input"), 0.);
                }
                if n(&r, "size") == 2f64.powi(-40) {
                    close(n(&r, "offer"), n(b, "offer"));
                    assert_eq!(i(&r, "count"), 1)
                }
            }
        }
    }
    assert_eq!((count, act), (56, 54));
    let s = load(root, "timing");
    for r in table(&s) {
        if i(&r, "stride") == 2 && n(&r, "spread") == 0.125 && n(&r, "offset") == 0. {
            assert_eq!(i(&r, "gap"), i(&r, "t") - 1);
            assert_eq!(i(&r, "paid"), usize::from(i(&r, "t") <= 13));
        }
        close(n(&r, "odd").powi(2), n(&r, "offer"));
        assert_eq!(i(&r, "paid"), usize::from(n(&r, "offer") >= 1. / 64.));
    }
    let s = load(root, "shoal");
    let rows = table(&s);
    for batch in rows.chunks_exact(77) {
        let mut old = false;
        let mut starts = 0;
        let mut energy = 0.;
        for r in batch {
            energy += n(r, "selected");
            close(energy, n(r, "input"));
            let active = n(r, "selected") > 0.;
            starts += usize::from(active && !old);
            old = active;
            assert_eq!(i(r, "starts"), starts);
            assert_eq!(i(r, "count"), 0);
            assert!(n(r, "peak") < 1. / 64.);
            close(energy, sum(r, "energy spent"));
        }
        assert_eq!(
            starts,
            if batch[0]["left"] == batch[0]["right"] {
                4
            } else {
                3
            }
        );
    }
}

fn effects(root: &Path) {
    let s = load(root, "meeting");
    for r in table(&s) {
        let w = n(&r, "quantum");
        let a = i(&r, "first");
        let b = i(&r, "second");
        assert_eq!((a, b), (i(&r, "left"), i(&r, "right")));
        assert_eq!(i(&r, "repeat"), 0);
        let extra = usize::from(a + b >= if w == 0.125 { 1 } else { 2 });
        assert_eq!(i(&r, "extra"), extra);
        if extra == 1 {
            assert_eq!((i(&r, "site"), i(&r, "at")), (160, 8));
            close(2. * w, n(&r, "x").powi(2) + n(&r, "y").powi(2));
            if a == b {
                let same = r["a"] == r["b"];
                assert_eq!(same, n(&r, "y") == 0.);
                assert_ne!(same, n(&r, "x") == 0.);
            }
        }
    }
    let s = load(root, "margins");
    for r in table(&s) {
        if (r["case"] == "loss" && n(&r, "restitution") == 0.)
            || (r["case"] == "distance" && matches!(i(&r, "distance"), 31 | 33))
        {
            assert_eq!(i(&r, "extra"), 0);
        }
    }
    let s = load(root, "lattice");
    for r in table(&s) {
        let intersection = (i(&r, "distance") + 2 * i(&r, "lag")) % 4 == 0;
        if r["case"] == "sharp" {
            assert_eq!(i(&r, "extra"), usize::from(intersection))
        }
        if r["case"] == "standard" && i(&r, "lag") == 1 && matches!(i(&r, "distance"), 30 | 32 | 34)
        {
            assert_eq!(
                i(&r, "extra"),
                usize::from(intersection) * i(&r, "left") * i(&r, "right")
            );
        }
    }
    let s = load(root, "gain");
    let g = table(&s);
    let p = n(&g[0], "offer");
    let threshold = (0.125 / p - 1.) * 5.12 / 2.435;
    for r in &g {
        close(n(r, "offer"), p * (1. + n(r, "eta") * 2.435 / 5.12));
        assert_eq!(i(r, "later"), usize::from(n(r, "eta") >= threshold));
    }
    let s = load(root, "inquiry");
    let q = table(&s);
    for trial in q.iter().filter(|r| r["case"] == "paid") {
        let same = |case: &str| {
            one(&q, |r| {
                r["world"] == trial["world"] && r["query"] == trial["query"] && r["case"] == case
            })
        };
        let strong = same("strong");
        assert_eq!((i(trial, "paid"), i(strong, "paid")), (1, 0));
        for k in [
            "right",
            "left",
            "even",
            "odd",
            "offer",
            "reply",
            "reflection",
            "later",
        ] {
            close(n(trial, k), n(strong, k))
        }
        if trial["world"] == "ring" {
            let test = n(trial, "query");
            if test == 0. || test == 0.5 || test == -1. {
                assert_eq!(i(trial, "reply"), usize::from(test != -1.));
                assert_eq!(i(same("idle"), "reply"), usize::from(test == 0.5));
            }
        }
    }
}

fn strips(root: &Path) {
    let s = load(root, "processes");
    let p = table(&s);
    let mut complete = 0;
    for run in p.chunks_exact(25) {
        let end = &run[24];
        let world = end["world"];
        let j = i(end, "join");
        let stop = i(end, "stop");
        let (mut jobs, mut old) = (0, 0);
        for (t, r) in run.iter().enumerate() {
            assert_eq!(
                (i(r, "t"), i(r, "alive"), i(r, "sources")),
                (t, usize::from(t >= j), usize::from(t < stop))
            );
            close(n(r, "input"), sum(r, "energy discard spent"));
            jobs += i(r, "jobs");
            old += i(r, "source");
            assert_eq!((i(r, "total"), i(r, "source_total")), (jobs, old));
            if r["case"] == "strong" {
                for k in ["max_field", "max_motion", "max_light", "max_mass"] {
                    assert!(n(r, k) < 1e-13);
                }
                if world == "pair" {
                    assert_eq!(i(r, "all_equal"), 1);
                    if t >= j {
                        assert_eq!(i(r, "same_receiver"), 1);
                        complete += 1
                    }
                }
            }
        }
        if world == "line" && j == 6 && stop == 7 {
            assert_eq!(jobs, 1);
            assert_eq!(i(&run[8], "gap"), 7);
            assert_eq!(i(&run[8], "hit"), 1);
            assert_eq!(i(&run[8], "previous"), 0);
        }
        if j == stop {
            assert_eq!(jobs, 0)
        }
        if world == "pair" && j == 2 && stop == 8 {
            assert_eq!(
                jobs,
                usize::from(matches!(end["case"], "paid" | "opposite" | "strong"))
            );
            if end["case"] == "strong" {
                assert_eq!(old, 0);
            }
        }
    }
    assert_eq!(complete, 48);
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("foam", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new("docs/foam"), name) == load(Path::new(p), name),
                    "different file bytes for {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/foam"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_foam [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    budget(root);
    atlas(root);
    histories(root);
    effects(root);
    strips(root);
    println!(
        "Checked motion, optical outputs, extinction, fragments, payments and worker histories"
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_zero_and_small_residuals() {
        assert!(strict("atlas", "right", "0", "-0").is_err());
        assert!(strict("shoal", "peak", "0", "1e-16").is_err());
        assert!(strict("processes", "error", "0.1", "0.1").is_err());
        assert!(strict("histories", "odd", "NaN", "NaN").is_err());
        assert!(
            compare_tables::table(strict, "histories", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err()
        );
    }
}
