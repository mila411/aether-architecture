#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("flights", 1053),
    ("witness", 810),
    ("returns", 1920),
    ("delayed", 2240),
    ("focus", 840),
    ("meetings", 1782),
    ("swaps", 81),
    ("masks", 3840),
    ("blind", 17600),
    ("separation", 22528),
    ("tracks", 17184),
    ("visibility", 27),
    ("remains", 5090),
    ("reread", 825),
    ("horizon", 16),
    ("processes", 1075),
];

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(name: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if x.is_empty() {
        return Err("missing field");
    }
    if matches!(k, "case" | "split") {
        return Ok(0.);
    }
    if name == "remains" && matches!(k, "stock" | "paid_sequence" | "hit_sequence") {
        if x.chars().all(|c| c.is_digit(32)) {
            return Ok(0.);
        }
        return Err("invalid record");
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
    let s = load(root, "flights");
    for g in table(&s).chunks_exact(81) {
        let (mut jobs, mut flight) = (0, 0);
        for (t, r) in g.iter().enumerate() {
            let j = i(r, "paid");
            jobs += j;
            assert_eq!(i(r, "t"), t);
            assert_eq!(i(r, "jobs"), jobs);
            close(n(r, "mass") * 0.5 * (n(r, "hops") / 4.).powi(2), 0.125);
            close(n(r, "work"), j as f64 / 8.);
            assert_eq!(flight + 8 * j, i(r, "flying") + i(r, "received"));
            flight = i(r, "flying");
            assert_eq!(
                flight + i(r, "loose"),
                if r["distributed"] == "1" { 256 } else { 8 }
            );
            close(n(r, "kinetic"), flight as f64 / 64.);
            close(sum(r, "gain waste"), n(r, "received") / 64.);
            close(n(r, "ceiling"), sum(r, "kinetic motion") / 4.);
            close(sum(r, "heat kinetic motion escape"), n(&g[0], "input"));
            close(n(r, "momentum"), 0.);
        }
        assert_eq!(
            jobs,
            match g[0]["case"] {
                "fast" | "foam" | "abundant" => 2,
                "idle" => 0,
                _ => 1,
            }
        );
    }
    let s = load(root, "meetings");
    for g in table(&s).chunks_exact(81) {
        let mut energy = n(&g[0], "initial");
        let mut jobs = 0;
        let mut flight = if energy > 0. && g[0]["case"] != "warm" {
            16
        } else {
            0
        };
        for r in g {
            energy += n(r, "pulse");
            jobs += i(r, "paid");
            assert_eq!(jobs, i(r, "jobs"));
            close(energy, sum(r, "heat kinetic motion escape"));
            assert_eq!(flight + 8 * i(r, "paid"), i(r, "flight") + i(r, "landed"));
            flight = i(r, "flight");
            assert_eq!(
                flight + i(r, "supply"),
                if matches!(r["case"], "parked" | "stock") {
                    24
                } else {
                    16
                }
            );
            close(n(r, "offer"), n(r, "even").powi(2) + n(r, "odd").powi(2));
            assert_eq!(
                i(r, "here") == 1,
                n(r, "offer") >= 0.125 && i(r, "loaded") >= 8
            );
        }
        assert_eq!(
            g[8]["here"] == "1",
            matches!(g[0]["case"], "pair" | "warm" | "substitute" | "stock")
        );
        assert!(n(&g[80], "ceiling") < 0.125);
    }
    for r in table(&load(root, "returns")) {
        assert_eq!(i(&r, "jobs"), i(&r, "doses_landed"));
        assert_eq!(i(&r, "flying"), 0);
        if i(&r, "n") == 31 {
            assert_eq!((i(&r, "jobs"), i(&r, "loose_far")), (1, 4))
        } else {
            assert!(n(&r, "ceiling") < 0.125);
        }
        close(
            n(&r, "amp").powi(2),
            sum(&r, "escape heat") + 4. * n(&r, "ceiling"),
        );
    }
    let mut suppressed = 0;
    for r in table(&load(root, "delayed")) {
        assert!(n(&r, "ceiling") < 0.125);
        if n(&r, "again") > n(&r, "hit") {
            assert!(i(&r, "thermal_jobs") >= 2)
        }
        if i(&r, "jobs") == 1 && i(&r, "thermal_jobs") > 1 {
            suppressed += 1
        }
    }
    assert_eq!(suppressed, 3);
    for r in table(&load(root, "focus")) {
        assert_eq!(i(&r, "paid") + i(&r, "early"), i(&r, "prepaid"));
        let incoming = n(&r, "landed") / 64.;
        close(incoming, sum(&r, "gain thermal"));
        close(n(&r, "formula"), n(&r, "sine").powi(2) * incoming / 4.);
        if r["case"] != "intact" {
            close(n(&r, "offer"), n(&r, "formula"))
        }
        if r["case"] == "cold" {
            let m = i(&r, "m");
            assert_eq!((i(&r, "paid"), i(&r, "landed")), (2 * m, 8 * m));
            assert_eq!(
                i(&r, "paid_here") == 1,
                n(&r, "sine").powi(2) * m as f64 >= 4.
            );
        }
        assert_eq!(
            i(&r, "paid_here") == 1,
            i(&r, "dose") >= 8 && n(&r, "offer") >= 0.125
        );
    }
}

// Replay these launches by tracking individual quarter-site trajectories
// on the audit side. All separations in tracks.csv have even parity.
// No trajectory number, storage or label is sent to the material.
fn tracks(root: &Path) {
    let s = load(root, "tracks");
    let mut rows = table(&s);
    while !rows.is_empty() {
        let name = rows[0]["case"];
        let len = rows.iter().take_while(|r| r["case"] == name).count();
        let group = &rows[..len];
        let size = i(&group[0], "n");
        let (hops, amp, d) = match name {
            "loop" | "sink" | "brake" => (8, 3., 1. / 64.),
            "silence" | "silence_sink" => (4, 3.75, 1. / 128.),
            "gap" => (6, 6., 0.),
            "unit" => (2, 4., 0.125),
            _ => (8, 4., 0.125),
        };
        let mut mass: Vec<(usize, bool)> = Vec::new();
        let mut velocity = vec![0.; size];
        let mut strain = vec![0.; size];
        let mut jobs = 0;
        let mut stock = vec![0; size];
        match name {
            "substitute" => {
                for x in [32, 64] {
                    mass.extend([(4 * x, true), (4 * x, false)]);
                }
            }
            "pair" | "late" => {
                stock[32] = 8;
                stock[64] = 8;
            }
            "unit" => stock.fill(8),
            _ => stock[0] = 8,
        }
        for (t, g) in group.chunks_exact(size).enumerate() {
            let mut post = vec![[0.; 2]; size];
            let mut input = 0.;
            for (x, r) in g.iter().enumerate() {
                assert_eq!((t, x), (i(r, "t"), i(r, "i")));
                let mut bins = [0; 2];
                for &(q, right) in &mass {
                    if q / 4 == x {
                        bins[right as usize] += 1
                    }
                }
                assert_eq!([i(r, "left"), i(r, "right")], bins);
                assert_eq!(i(r, "loose"), stock[x]);
                let lit = if size == 96 {
                    (x == 32 && t == 0) || (x == 64 && t == usize::from(name == "late"))
                } else {
                    t == 0 && x == 0
                };
                let e = if lit { amp * amp } else { 0. };
                input += e;
                close(n(r, "v"), velocity[x]);
                close(n(r, "strain"), strain[x]);
                let (b, p) = (e / 64., velocity[x]);
                let v = ((1. - b) * p + e / 4.) / (1. + b);
                let u = strain[x];
                let m = v * v + u * u;
                let mix = if m > 0. { (v * v - u * u) / m } else { 0. };
                let potential = 0.25 * m * mix * mix;
                close(
                    n(r, "reflected"),
                    e * ((1. - b - 0.25 * p) / (1. + b)).powi(2),
                );
                close(n(r, "motion"), p * p + u * u);
                close(n(r, "light"), potential);
                close(n(r, "offer"), potential);
                let paid = potential >= 0.125 && stock[x] >= 8;
                close(n(r, "dump"), potential - 0.125 * usize::from(paid) as f64);
                assert_eq!(i(r, "paid") == 1, paid);
                if paid {
                    mass.extend([(4 * x, true), (4 * x, false)]);
                    jobs += 1;
                    stock[x] -= 8;
                }
                let scale = 0.5 * (1. - 0.5 * mix * mix).sqrt();
                post[x] = [(v + u) * scale, (v - u) * scale];
            }
            let mut hits = vec![0; size];
            for _ in 0..hops {
                let mut next = Vec::new();
                for (p, direction) in mass.drain(..) {
                    let q = (p + if direction { 1 } else { 4 * size - 1 }) % (4 * size);
                    if let Some(j) = next.iter().position(|&p| p == (q, !direction)) {
                        next.swap_remove(j);
                        assert_eq!(q % 4, 0);
                        hits[q / 4] += 8;
                    } else {
                        next.push((q, direction))
                    }
                }
                mass = next;
            }
            let mut change = 0.;
            for (x, r) in g.iter().enumerate() {
                assert_eq!(jobs, i(r, "jobs"));
                assert_eq!(hits[x], i(r, "deposit"));
                stock[x] += hits[x];
                assert_eq!(stock[x], i(r, "end_loose"));
                let avg = |j: usize, k: usize| {
                    d * (post[(j + size - 1) % size][k] + post[(j + 1) % size][k])
                        + (1. - 2. * d) * post[j][k]
                };
                let (a, b) = (avg((x + size - 2) % size, 0), avg((x + 2) % size, 1));
                let incident = hits[x] as f64 / 64.;
                let v = a + b;
                velocity[x] =
                    if hits[x] == 0 || name == "silence_sink" || (t >= 15 && name == "sink") {
                        v
                    } else {
                        0.75_f64.sqrt() * v
                            + if name == "brake" && t >= 15 {
                                0.
                            } else {
                                0.5 * incident.sqrt()
                            }
                    };
                strain[x] = a - b;
                close(n(r, "gain"), velocity[x].powi(2) - v * v);
                close(sum(r, "gain waste"), incident);
                close(n(r, "end_motion"), velocity[x].powi(2) + strain[x].powi(2));
                change += sum(r, "end_motion end_heat light reflected") - sum(r, "motion heat")
                    + n(r, "paid") / 8.
                    - incident;
            }
            close(input, change);
        }
        rows.drain(..len);
    }
}

fn compare(root: &Path) {
    let s = load(root, "witness");
    let w = table(&s);
    for r in &w {
        if matches!(r["case"], "weak" | "uniform" | "cross") {
            assert_eq!(i(r, "jobs"), i(r, "control_jobs") + 32);
            assert_eq!(i(r, "state_equal"), 1);
            assert_eq!(n(r, "light_diff"), 0.);
        }
    }
    let end = one(&w, |r| r["case"] == "weak" && r["t"] == "80");
    assert_eq!(i(end, "control_jobs"), 0);
    for r in table(&load(root, "swaps")) {
        assert_eq!(i(&r, "jobs"), i(&r, "control_jobs") + 2);
        assert_eq!(i(&r, "retained_equal"), 1);
        for k in [
            "light_gap",
            "motion_gap",
            "heat_gap",
            "parts_gap",
            "initial_gap",
        ] {
            assert_eq!(n(&r, k), 0.)
        }
    }
    let s = load(root, "reread");
    let rows = table(&s);
    for r in &rows {
        assert_eq!((i(r, "old_a"), i(r, "old_b")), (13, 15));
        if r["offset"] == "0" {
            assert_eq!(n(r, "flow_gap") + n(r, "stock_gap"), 0.);
            assert!(n(r, "heat_gap") > 0.);
        }
        if r["case"] == "intact" {
            assert_eq!(i(r, "paid_gap"), 0);
            if i(r, "wait") >= 1280 {
                assert_eq!(n(r, "light_gap"), 0.)
            }
        }
    }
    let g = one(&rows, |r| {
        r["case"] == "below" && r["wait"] == "33" && r["offset"] == "0"
    });
    assert!(n(g, "offer_a") > 0.125 && n(g, "offer_b") < 0.125);
    for records in table(&load(root, "processes")).chunks_exact(25) {
        let mut jobs = 0;
        for (t, r) in records.iter().enumerate() {
            assert_eq!(i(r, "t"), t);
            jobs += i(r, "paid");
            assert_eq!(jobs, i(r, "jobs"));
            close(n(r, "energy"), sum(r, "escape heat kinetic motion"));
            for keys in ["flying loose", "momentum"] {
                close(sum(r, keys), sum(&records[0], keys))
            }
            if matches!(r["case"], "pair" | "warm" | "substitute" | "newborn") {
                assert_eq!(i(r, "middle_same"), 1)
            }
        }
        let case = records[0]["case"];
        if case == "newborn" {
            assert_eq!(i(&records[2], "spawn"), 1)
        }
        if case == "loop" {
            assert_eq!(i(&records[16], "here"), 1)
        }
        if case == "skew" {
            assert_eq!(n(&records[0], "momentum"), 0.25)
        }
    }
}

fn lags(root: &Path) {
    for r in table(&load(root, "masks")) {
        let m = i(&r, "mask") as u8;
        let mut window = m;
        let mut jobs = i(&r, "primary").count_ones() as usize + i(&r, "other");
        for j in 1..=4 {
            window &= window.rotate_right(1);
            assert_eq!(i(&r, &format!("want{j}")), window as usize);
            let actual = i(&r, &format!("actual{j}")) as u8;
            if r["case"] == "clear" {
                assert_eq!(actual, m & m.rotate_right(j))
            }
            jobs += actual.count_ones() as usize;
        }
        assert_eq!(jobs, i(&r, "all"));
        assert_eq!(i(&r, "initial"), i(&r, "loose") + i(&r, "flight"));
        close(
            n(&r, "input"),
            sum(&r, "escape heat") + 4. * n(&r, "ceiling"),
        );
    }
    for file in ["blind", "separation"] {
        for r in table(&load(root, file)) {
            let (m, len, k) = (i(&r, "mask"), i(&r, "n"), i(&r, "lag"));
            let mut want = 0;
            for j in 0..len {
                if m >> j & 1 == 1 && m >> ((j + k) % len) & 1 == 1 {
                    want |= 1usize << j
                }
            }
            assert_eq!(want, i(&r, "want"));
            for (field, total) in [("want", "pairs"), ("hit", "contacts"), ("paid", "jobs")] {
                assert_eq!(i(&r, field).count_ones() as usize, i(&r, total));
            }
            assert_eq!(
                i(&r, "flying") + i(&r, "loose"),
                8 * m.count_ones() as usize
            );
            let amps = len - usize::from(r["case"] == "absent");
            close(
                n(&r, "amp").powi(2) * amps as f64,
                sum(&r, "escape heat usable"),
            );
            if r["case"] == "clear" {
                assert_eq!(i(&r, "extra"), 0);
                assert_eq!(i(&r, "paid"), if k <= 4 { want } else { 0 });
                if (1..=5).contains(&k) {
                    assert_eq!(i(&r, "hit"), want);
                }
                if k == 5 {
                    assert!(n(&r, "max_offer") < 0.12)
                }
            }
            if matches!(r["case"], "lean" | "full" | "mist") && k <= 8 {
                assert_eq!(i(&r, "paid"), want)
            }
        }
    }
}

// A second discrete reconstruction using two ordinary arrays. Try all
// rotations in both directions, without the simulator's bit operations.
fn least(x: &[u8]) -> Vec<u8> {
    let mut best = x.to_vec();
    let mut test = best.clone();
    for _ in 0..2 {
        for _ in 0..x.len() {
            test.rotate_left(1);
            if test < best {
                best.clone_from(&test)
            }
        }
        test.reverse();
    }
    best
}
fn predict(x: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let len = x.len();
    let mut east = x.to_vec();
    let mut west = x.to_vec();
    let mut piles = vec![0; 2 * len];
    let mut hits = Vec::new();
    for k in 1..=len + 4 {
        let mut total = 0;
        for (j, u) in east.iter_mut().enumerate() {
            let v = &mut west[(j + k) % len];
            if *u == 1 && *v == 1 {
                total += 1;
                if k > 4 {
                    piles[(2 * j + k) % (2 * len)] += 1;
                    *u = 0;
                    *v = 0;
                }
            }
        }
        hits.push(total)
    }
    assert!(east.iter().chain(&west).all(|&v| v == 0));
    (hits, least(&piles))
}
fn decode(s: &str) -> Vec<u8> {
    s.chars().map(|x| x.to_digit(32).unwrap() as u8).collect()
}
fn inverse(root: &Path) {
    let s = load(root, "remains");
    let mut archive = BTreeMap::new();
    let mut first = usize::MAX;
    let mut piles = BTreeMap::new();
    for r in table(&s) {
        let len = i(&r, "n");
        let stock = decode(r["stock"]);
        let mut hits = decode(r["hit_sequence"]);
        let paid = decode(r["paid_sequence"]);
        let total = |x: &[u8]| x.iter().map(|&v| v as usize).sum::<usize>();
        assert_eq!(total(&hits), i(&r, "total"));
        assert_eq!(total(&paid), total(&hits));
        assert_eq!(total(&stock), i(&r, "doses"));
        assert_eq!(stock.iter().filter(|&&x| x > 0).count(), i(&r, "readouts"));
        if let Some(old) = piles.insert((len, r["stock"]), i(&r, "total")) {
            if i(&r, "total") != old {
                first = first.min(len)
            }
        }
        hits.remove(0);
        hits.truncate(len + 4);
        assert!(archive
            .insert((len, i(&r, "pattern")), (hits, stock))
            .is_none());
    }
    assert_eq!(first, 14);
    let s = load(root, "horizon");
    for r in table(&s) {
        let len = i(&r, "n");
        let mut seen: BTreeMap<_, usize> = BTreeMap::new();
        let mut shapes = 0;
        for pattern in 0..1 << len {
            let x: Vec<_> = format!("{pattern:0len$b}")
                .bytes()
                .map(|v| v - b'0')
                .collect();
            if least(&x) != x {
                continue;
            }
            let key = predict(&x);
            if len <= 16 {
                assert_eq!(archive.remove(&(len, pattern)), Some(key.clone()))
            }
            if let Some(old) = seen.insert(key, pattern) {
                assert_eq!((len, old, pattern), (19, 9483, 10509));
                assert_eq!((i(&r, "first"), i(&r, "second")), (old, pattern));
            }
            shapes += 1;
        }
        assert_eq!((shapes, seen.len()), (i(&r, "shapes"), i(&r, "views")));
    }
    assert!(archive.is_empty());
    for r in table(&load(root, "visibility")) {
        assert_eq!(
            sum(&r, "still_flying rotational_failures uncertified extra"),
            0.
        );
        assert_eq!(i(&r, "combined"), i(&r, "shapes"));
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("spindrift", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new("docs/spindrift"), name) == load(Path::new(p), name),
                    "different file bytes for {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/spindrift"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_spindrift [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    budget(root);
    tracks(root);
    compare(root);
    lags(root);
    inverse(root);
    println!(
        "Checked energy, material, flights, lag products, counterexamples and process records"
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_zero_and_small_residuals() {
        assert!(strict("tracks", "right", "0", "-0").is_err());
        assert!(strict("flights", "peak", "0", "1e-16").is_err());
        assert!(strict("processes", "error", "0.1", "0.1").is_err());
        assert!(strict("witness", "odd", "NaN", "NaN").is_err());
        assert!(compare_tables::table(strict, "witness", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err());
    }
}
