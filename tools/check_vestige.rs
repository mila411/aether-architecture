#![forbid(unsafe_code)]
//! Standalone audit. This binary does not link a simulation crate.
mod compare_tables;
use std::{
    collections::BTreeMap,
    f64::consts::{PI, TAU},
    fs,
    path::Path,
    process::ExitCode,
};
const FILES: &[(&str, usize)] = &[
    ("ask", 108),
    ("both", 39),
    ("changes", 204),
    ("controls", 102),
    ("coupled", 448),
    ("cuts", 144),
    ("draws", 129),
    ("elsewhere", 28),
    ("episodes", 22),
    ("frontier", 2112),
    ("hold", 121),
    ("intervene", 896),
    ("junction", 1024),
    ("local", 336),
    ("location", 180),
    ("match", 18),
    ("mesh", 84),
    ("pair", 16),
    ("paths", 672),
    ("phase", 264),
    ("processes", 24),
    ("readers", 366),
    ("rebuild", 160),
    ("refine", 2112),
    ("repeat", 24),
    ("routes", 9),
    ("routes_mesh", 11),
    ("scale", 560),
    ("soft", 152),
    ("sparks", 75),
    ("splice", 2401),
    ("switches", 24),
    ("tied", 147),
    ("window", 40),
];

fn strict(_: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x.is_empty() || x != y {
        return Err("missing or changed field");
    }
    if key.ends_with("_bits") {
        if x.len() != 16 || !u64::from_str_radix(x, 16).is_ok_and(|u| f64::from_bits(u).is_finite())
        {
            return Err("bad binary64");
        }
    } else if matches!(key, "left" | "right") {
        if x != "-" {
            let mut last = None;
            for event in x.split('|') {
                let (s, t) = event.split_once('@').ok_or("bad action")?;
                let v = t.parse::<u32>().map_err(|_| "bad time")?;
                if !matches!(s, "1" | "-1") || last.is_some_and(|u| u >= v) {
                    return Err("bad action order");
                }
                last = Some(v);
            }
        }
    } else if matches!(
        key,
        "place"
            | "route"
            | "cut"
            | "seed"
            | "control"
            | "scope"
            | "case"
            | "where"
            | "range"
            | "reading"
            | "source"
            | "arrangement"
    ) {
        if !x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("invalid label");
        }
    } else if !x.parse::<f64>().is_ok_and(f64::is_finite) {
        return Err("invalid number");
    }
    Ok(0.)
}

type Row<'a> = BTreeMap<&'a str, &'a str>;
fn rows(csv: &str) -> Vec<Row<'_>> {
    let mut lines = csv.lines();
    let keys = lines.next().unwrap().split(',');
    lines
        .map(|line| keys.clone().zip(line.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    r[k].parse().unwrap()
}
fn i(r: &Row, k: &str) -> i32 {
    r[k].parse().unwrap()
}
fn load(p: &Path, k: &str) -> String {
    fs::read_to_string(p.join(format!("{k}.csv"))).unwrap()
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 3e-9 * (1. + a.abs().max(b.abs())),
        "{a} against {b}"
    );
}
fn exact(a: f64, b: f64) {
    assert!((a - b).abs() <= 5e-13, "{a} against {b}");
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, directory] => {
            if compare_tables::check("vestige", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(file, _) in FILES {
                assert!(
                    load(Path::new(directory), file) == load(Path::new("docs/vestige"), file),
                    "bytes in {file}"
                );
            }
            directory
        }
        [_, f, directory] if f == "--relations" => {
            println!("Selected relations only. No byte reproduction claim.");
            for &(file, count) in FILES {
                let text = load(Path::new(directory), file);
                assert_eq!(
                    text.lines().next(),
                    load(Path::new("docs/vestige"), file).lines().next()
                );
                compare_tables::table(strict, file, count, &text, &text).unwrap();
            }
            directory
        }
        _ => {
            eprintln!("usage: check_vestige [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    for &(file, _) in FILES {
        for r in rows(&load(root, file)) {
            for k in ["error", "balance"] {
                if r.contains_key(k) {
                    assert!((0.0..2e-10).contains(&n(&r, k)), "{file} {k}");
                }
            }
        }
    }
    records(root);
    selections(root);
    independent(root);
    crossed(root);
    location(root);
    println!("Verified local paths, crossed bonds, interventions, accounts, receipts, price intervals and an independent replay.");
    ExitCode::SUCCESS
}

// Reconstruct both optical channels by pulling the previous departures
// at the receiver. Use unwrapped phase, absolute crest counts, the actual
// trigonometric angle and a Newton solve of the energy-preserving step.
// None of the production contact, transport or shutter code is used.
#[derive(Clone, Copy, Default)]
struct Point {
    q: f64,
    p: f64,
    a: f64,
    b: f64,
    discharge: f64,
}
fn winding(q: f64) -> f64 {
    ((q + PI) / TAU).floor()
}
fn phase(q: f64) -> f64 {
    q - winding(q) * TAU
}
fn coast(q: &mut f64, p: &mut f64, h: f64) {
    let mut x = h * *p;
    let mut force = 0.;
    for _ in 0..6 {
        let z = x / 2.;
        let (mut s, c) = z.sin_cos();
        let (g, v) = (*q + z).sin_cos();
        let ds = if z.abs() < 1e-5 {
            -z / 3. + z.powi(3) / 30.
        } else {
            (z * c - s) / (z * z)
        };
        s = if z == 0. { 1. } else { s / z };
        force = g * s;
        let f = x - h * *p + h * h * force / 8.;
        let derivative = 1. + h * h * (v * s + g * ds) / 16.;
        x -= f / derivative;
    }
    *q += x;
    *p -= h * force / 4.;
}
fn meet(p: Point, a: f64, b: f64, draw: f64, steps: u32) -> Point {
    if p.q == 0. && p.p == 0. && (a == 0. || b == 0.) {
        return Point {
            a,
            b,
            ..Point::default()
        };
    }
    let angle = (0.875 + 0.125 * p.q.cos()).acos() + 2. * (a * b * 0.25).atan();
    let (s, c) = angle.sin_cos();
    let (u, w) = ((a + b) * 0.5, (a - b) * 0.5);
    let v = c * u - s * p.p;
    let mut x = Point {
        q: p.q,
        p: c * p.p + s * u,
        a: v + w,
        b: v - w,
        discharge: 0.,
    };
    for _ in 0..steps {
        coast(&mut x.q, &mut x.p, 1. / f64::from(steps));
    }
    let sign = winding(x.q) - winding(p.q);
    if sign != 0. {
        let available = x.p * x.p - 0.5 * (1. + x.q.cos());
        x.discharge = sign * draw * available.max(0.);
        x.p = (x.p * x.p - x.discharge.abs()).max(0.).sqrt().copysign(x.p);
    }
    x
}

fn evolve(old: &[Point], depth: usize, draw: f64, steps: u32) -> Vec<Point> {
    old.iter()
        .enumerate()
        .map(|(k, &p)| {
            let plane = (k / 24 + depth - 1) % depth * 24;
            let a = old[plane + (k + 23) % 24].a;
            let b = old[plane + (k + 1) % 24].b;
            meet(p, a, b, draw, steps)
        })
        .collect()
}
fn specimen(depth: usize, reflect: bool) -> Vec<Point> {
    let mut s = vec![Point::default(); 24 * depth];
    for k in 0..depth {
        let sign = if reflect && k == 0 { -1. } else { 1. };
        s[24 * k].q = sign * PI / 2.;
        s[24 * k].p = sign * -2.;
    }
    s
}

fn independent(root: &Path) {
    let book = load(root, "paths");
    for draw in [0., 1. / 64., 1. / 16.] {
        let mut w = specimen(1, false);
        let list = rows(&book);
        for t in 0..48 {
            let next = evolve(&w, 1, draw, 4);
            for (k, key) in [(0, "A"), (12, "B")] {
                let r = list
                    .iter()
                    .find(|r| n(r, "load") == draw && r["place"] == key && i(r, "t") == t)
                    .unwrap();
                let p = next[k];
                near(w[(k + 23) % 24].a, n(r, "a"));
                near(w[(k + 1) % 24].b, n(r, "b"));
                near(p.a, n(r, "out_a"));
                near(p.b, n(r, "out_b"));
                near(phase(p.q), n(r, "phase"));
                near(p.p, n(r, "rate"));
                near(p.discharge, n(r, "crest") * n(r, "paid"));
            }
            w = next;
        }
    }
    for (depth, want) in [(1, 24), (49, 98)] {
        let mut normal = specimen(depth, false);
        let mut lost = normal.clone();
        let mut change = None;
        for t in 0..100 {
            let sources = [(depth - 1) * 24 + 23, (depth - 1) * 24 + 1];
            if normal[sources[0]].a != lost[sources[0]].a
                || normal[sources[1]].b != lost[sources[1]].b
            {
                change.get_or_insert(t);
            }
            normal = evolve(&normal, depth, 1. / 64., 4);
            lost = evolve(&lost, depth, 1. / 64., 4);
            if t == 0 {
                lost[0].a = 0.;
                lost[0].b = 0.;
            }
        }
        assert_eq!(change, Some(want));
    }
    // Full stack to a pair of paid gates. Sign comes from measured travel.
    for (name, steps, scale, draw, price) in [
        ("junction", 4, 4096., 117. / 128., 1. / 8192.),
        ("rebuild", 24, 3500., 51. / 64., 0.0005115466706683543),
    ] {
        let file = load(root, name);
        let data = rows(&file);
        let mut world = specimen(49, true);
        let mut pair = [Point::default(); 2];
        let mut incoming = [0.; 2];
        let mut acts = vec![];
        for t in 0..48 {
            let r = data
                .iter()
                .find(|v| i(v, "t") == t && (name != "junction" || n(v, "draw") == draw))
                .unwrap();
            world = evolve(&world, 49, 1. / 16., steps);
            for (k, side) in ["left", "right"].iter().enumerate() {
                let a = incoming[k];
                near(a, n(r, &format!("{side}_in")));
                let h = meet(pair[k], a, a, draw, steps);
                pair[k] = h;
                near(phase(h.q), n(r, &format!("{side}_q")));
                near(h.discharge.abs() / scale, n(r, &format!("{side}_paid")));
                let status = if h.discharge.abs() / scale >= price {
                    h.discharge.signum() as i32
                } else {
                    0
                };
                assert_eq!(status, i(r, &format!("{side}_act")));
                if status != 0 {
                    acts.push((t, k, status));
                }
            }
            let [a, b, c] = [0, 24, 72].map(|k| {
                let d = world[k].discharge;
                d.signum() * (scale * d.abs()).sqrt()
            });
            incoming = [(a + b + c) / 2., (a + b - c) / 2.];
        }
        if steps == 4 {
            assert_eq!(acts, [(41, 0, -1), (47, 1, 1)]);
        } else {
            assert_eq!(acts, [(40, 0, -1), (45, 1, 1)]);
        }
    }
}

fn records(root: &Path) {
    let controls = load(root, "controls");
    let checks = rows(&controls);
    let mut pairs = 0;
    for (j, b) in checks.iter().enumerate() {
        near(
            n(b, "start"),
            [
                "final",
                "other",
                "bypassed",
                "removed",
                "scattered",
                "stored",
                "delivered",
            ]
            .map(|k| n(b, k))
            .iter()
            .sum(),
        );
        if b["cut"] == "dim" {
            let a = &checks[j - 1];
            assert_eq!(a["cut"], "dim_before");
            for (key, value) in b {
                if !matches!(*key, "cut" | "removed" | "scattered" | "error") {
                    assert_eq!(*value, a[key]);
                }
            }
            exact(
                n(a, "removed") + n(a, "scattered"),
                n(b, "removed") + n(b, "scattered"),
            );
            pairs += 1;
        }
    }
    assert_eq!(pairs, 8);
    let traces = load(root, "intervene");
    let all = rows(&traces);
    for path in all.chunks_exact(112) {
        for (k, r) in path.iter().enumerate() {
            assert_eq!(i(r, "t"), k as i32);
            let e = n(r, "p").powi(2) + (n(r, "q") / 2.).sin().powi(2);
            near(n(r, "energy"), e);
            assert_eq!(
                i(r, "code"),
                i(r, "crest") * (4096. * n(r, "work")).floor() as i32
            );
        }
        let first = path
            .iter()
            .zip(&all)
            .position(|(a, b)| a["a"] != b["a"] || a["b"] != b["b"]);
        let want = match (path[0]["route"], path[0]["cut"]) {
            (_, "free") | ("advance", "home") => None,
            ("ring", "first") => Some(24),
            ("advance", "first") => Some(98),
            (_, "all") => Some(35),
            ("ring", "home") => Some(26),
            _ => unreachable!(),
        };
        assert_eq!(first, want);
    }
    let local = load(root, "local");
    let w = rows(&local);
    for (t, x) in w[..112].iter().enumerate() {
        for y in [&w[112 + t], &w[224 + t]] {
            for &k in x.keys().filter(|&&k| k != "route") {
                assert_eq!(x[k], y[k]);
            }
        }
    }
    for r in rows(&load(root, "routes_mesh")) {
        assert_eq!(
            (
                i(&r, "local"),
                i(&r, "first_ring"),
                i(&r, "first_advance"),
                i(&r, "renewal")
            ),
            (-1, 24, 98, 43)
        );
    }
    for r in rows(&load(root, "cuts")) {
        near(
            n(&r, "supply"),
            n(&r, "final") + n(&r, "removed") + n(&r, "escape"),
        );
        if n(&r, "load") != 1. / 64. {
            continue;
        }
        let key = (r["route"], r["cut"]);
        let gone = (i(&r, "first_in"), i(&r, "renewal"));
        match key {
            ("ring", "first" | "opening") | ("advance", "foreign") => assert_eq!(gone, (24, -1)),
            ("advance", "first" | "opening" | "all_out") => assert_eq!(gone, (98, 43)),
            ("ring", "near") | ("advance", "far") | (_, "all") => assert_eq!(gone, (35, -1)),
            ("advance", "home") => assert_eq!(gone, (-1, -1)),
            _ => {}
        }
    }
    let mut seen = vec![];
    for r in rows(&load(root, "tied")) {
        assert_eq!(i(&r, "turned"), 22);
        if r["route"] == "advance" && i(&r, "first_in") >= 0 {
            seen.push(i(&r, "layer"));
            assert_eq!(i(&r, "first_in"), 72 - i(&r, "layer"));
            assert_eq!(i(&r, "renewal") < 0, i(&r, "layer") == 37);
        }
    }
    assert_eq!(seen, [25, 27, 29, 31, 33, 35, 37]);
    for r in rows(&load(root, "elsewhere")) {
        near(
            n(&r, "initial"),
            n(&r, "removed") + n(&r, "spent") + n(&r, "final"),
        );
        if r["arrangement"] == "starts_24" && r["route"] == "advance" && r["cut"] == "free" {
            assert_eq!(
                (
                    i(&r, "lit"),
                    i(&r, "first_local"),
                    i(&r, "second"),
                    i(&r, "renewal")
                ),
                (23, 49, 47, 43)
            );
        }
    }
    let mut service = BTreeMap::new();
    for r in rows(&load(root, "processes")) {
        let a = i(&r, "code").abs();
        assert_eq!(a, (4096. * n(&r, "work")).floor() as i32);
        let decision = match a {
            32..=64 => "aligned",
            16..=31 | 65..=96 => "reversed",
            _ => "abstain",
        };
        assert_eq!(r["reading"], decision);
        assert_eq!(i(&r, "accept"), i32::from(decision == "aligned"));
        exact(n(&r, "work"), n(&r, "spent") + n(&r, "waste"));
        exact(n(&r, "work"), n(&r, "any_spent") + n(&r, "any_waste"));
        if i(&r, "accept") == 1 {
            service
                .entry((r["route"].to_string(), i(&r, "local")))
                .or_insert_with(Vec::new)
                .push(i(&r, "t"));
        }
    }
    assert_eq!(service.len(), 4);
    assert!(service.values().all(|v| v == &[39, 44]));

    let waves = load(root, "junction");
    let list = rows(&waves);
    for draw in [0.125, 117. / 128.] {
        let mut old = [0.0; 2];
        let mut actions = vec![];
        let mut mismatch = None;
        for r in list.iter().filter(|r| n(r, "draw") == draw) {
            let t = i(r, "t");
            let [x, y] = [n(r, "left_in"), n(r, "right_in")];
            near(x, old[0]);
            near(y, old[1]);
            let (u, v, z) = (n(r, "u"), n(r, "v"), n(r, "z"));
            old = [32. * (u + v + z), 32. * (u + v - z)];
            if t == 3 {
                assert!(x < 0. && x == -y);
            }
            if t > 3 && x != y {
                mismatch.get_or_insert(t);
            }
            if t < 39 {
                exact(n(r, "left_q"), -n(r, "right_q"));
                exact(n(r, "left_p"), -n(r, "right_p"));
                assert!(n(r, "left_e") < 1. && n(r, "right_e") < 1.);
            }
            for side in ["left", "right"] {
                let work = n(r, &format!("{side}_paid"));
                let dir = i(r, &format!("{side}_act"));
                assert_eq!(dir != 0, work >= 1. / 8192.);
                if dir != 0 && t <= 117 {
                    actions.push((t, side, dir));
                }
            }
        }
        assert_eq!(mismatch, Some(153));
        if draw > 0.5 {
            assert_eq!(
                actions,
                [
                    (41, "left", -1),
                    (47, "right", 1),
                    (115, "left", 1),
                    (116, "right", 1),
                    (117, "left", -1),
                    (117, "right", -1)
                ]
            );
        }
    }
}

fn selections(root: &Path) {
    let grid = load(root, "draws");
    let v = rows(&grid);
    let ok: Vec<_> = v.iter().filter(|r| i(r, "works") == 1).collect();
    assert_eq!(ok.len(), 1);
    exact(n(ok[0], "draw"), 117. / 128.);
    assert_eq!(i(ok[0], "left_turn"), -1);
    assert_eq!(i(ok[0], "right_turn"), 47);
    assert_eq!(i(ok[0], "right_units"), 5);
    for file in ["draws", "scale", "switches", "repeat"] {
        for r in rows(&load(root, file)) {
            near(
                n(&r, "input"),
                n(&r, "stored") + n(&r, "lost") + n(&r, "released") + n(&r, "cleared"),
            );
            near(
                n(&r, "used"),
                (n(&r, "left_count") + n(&r, "right_count")) / 8192.,
            );
            assert!(n(&r, "released") + 1e-14 >= n(&r, "used"));
        }
    }
    let mut counts = [0; 5];
    for r in rows(&load(root, "frontier")) {
        let (l, h) = (n(&r, "low"), n(&r, "high"));
        let pass = i(&r, "prepared") == 1
            && l < h
            && i(&r, "left_port") == -1
            && i(&r, "right_port") == 1
            && i(&r, "left_at") >= i(&r, "common")
            && i(&r, "right_at") >= i(&r, "common");
        let both = pass && i(&r, "left_dir") == -1 && i(&r, "right_dir") == 1;
        let early = both
            && i(&r, "left_turn") <= i(&r, "left_at")
            && i(&r, "right_turn") <= i(&r, "right_at");
        let repeated = both && n(&r, "burst_low") < h;
        let fixed = both && l < n(&r, "price") && n(&r, "price") <= h;
        for (k, (key, flag)) in [
            ("possible", pass),
            ("both", both),
            ("by", early),
            ("burst_both", repeated),
            ("fixed_both", fixed),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(i(&r, key), i32::from(flag));
            counts[k] += usize::from(flag);
        }
        if both {
            assert!((3..=4).contains(&(i(&r, "left_turn") - i(&r, "left_at"))));
        }
    }
    assert_eq!(counts, [225, 43, 0, 14, 1]);

    let mut best = 0.;
    let mut optimum = None;
    let mut count = 0;
    for r in rows(&load(root, "refine")) {
        let (mut low, mut high) = (0.0f64, f64::INFINITY);
        let mut both = true;
        for grid in ["8", "16", "32"] {
            low = low.max(n(&r, &format!("low{grid}")));
            high = high.min(n(&r, &format!("high{grid}")));
            both &= i(&r, &format!("both{grid}")) == 1;
        }
        exact(high - low, n(&r, "margin"));
        assert_eq!(i(&r, "both"), i32::from(both && high > low));
        if both && high > low {
            count += 1;
            if high - low > best {
                best = high - low;
                optimum = Some((i(&r, "inverse_scale"), i(&r, "j"), (high + low) / 2.));
            }
        }
    }
    assert_eq!(count, 16);
    let (units, j, price) = optimum.unwrap();
    assert_eq!((units, j), (3500, 51));
    exact(price, 0.0005115466706683543);
    let mut checks = vec![];
    for r in rows(&load(root, "hold")) {
        near(
            n(&r, "supply"),
            n(&r, "final")
                + n(&r, "unused")
                + n(&r, "output")
                + n(&r, "absorbed")
                + n(&r, "stored"),
        );
        exact(n(&r, "scale"), 1. / f64::from(units));
        exact(n(&r, "draw"), f64::from(j) / 64.);
        exact(n(&r, "price"), price);
        if i(&r, "slots") == 112 && r["source"] == "check" {
            checks.push(i(&r, "sub"));
            assert_eq!(i(&r, "fixed_both"), 1);
            assert_eq!((r["left"], r["right"]), ("-1@40", "1@45"));
            assert_eq!((i(&r, "left_turn"), i(&r, "right_turn")), (43, 47));
        }
        if i(&r, "slots") == 128 && r["source"] == "check" && i(&r, "sub") == 24 {
            assert_eq!(i(&r, "unequal"), 125);
            assert_eq!(r["right"], "1@45|1@127");
        }
    }
    assert_eq!(checks, [4, 12, 24, 48, 64, 96]);
    let mut failed = 0;
    for r in rows(&load(root, "changes")) {
        if i(&r, "unresolved") >= 0 {
            failed += 1;
            assert_eq!(i(&r, "possible"), 0);
        }
    }
    assert_eq!(failed, 15);
}

// Reconstruct the crossed bonds backwards from the receiving end. This
// graph knows only wiring and permits every possible optical scattering.
fn past(k: usize) -> [usize; 2] {
    let target = match k {
        0 => 24,
        576 => 0,
        _ => k / 24,
    };
    let from = (target + 48) % 49 * 24;
    [from + (k + 23) % 24, from + (k + 1) % 24]
}
fn incoming_walks(to: usize) -> Vec<usize> {
    let mut distance = vec![usize::MAX; 1176];
    let mut frontier = vec![to];
    for n in 1..=1176 {
        let mut pre = vec![];
        for &k in &frontier {
            for j in past(k) {
                if distance[j] == usize::MAX {
                    distance[j] = n;
                    pre.push(j);
                }
            }
        }
        frontier = pre;
        if frontier.is_empty() {
            break;
        }
    }
    assert!(distance.iter().all(|&d| d < usize::MAX));
    distance
}

#[derive(Default)]
struct Observed {
    first: Option<i32>,
    turn: Option<i32>,
    arc: f64,
    payments: i32,
    accepted: i32,
    codes: [i32; 2],
}
fn crossed(root: &Path) {
    let text = load(root, "splice");
    let matrix = rows(&text);
    let mut found = [0; 3];
    for target in 0..49 {
        let d = incoming_walks(target * 24);
        let entry = match target {
            0 => 24,
            24 => 0,
            y => y,
        };
        for y in 0..49 {
            let r = &matrix[y * 49 + target];
            assert_eq!((i(r, "donor"), i(r, "target")), (y as i32, target as i32));
            assert_eq!(i(r, "reached"), 1176);
            assert_eq!(i(r, "hops"), d[24 * y] as i32);
            assert_eq!(i(r, "across"), d[24 * y + 12] as i32);
            assert_eq!(
                (
                    i(r, "matched"),
                    i(r, "renewal"),
                    i(r, "code39"),
                    i(r, "code44")
                ),
                (112, 43, -36, -62)
            );
            exact(n(r, "collected"), 0.9375);
            assert!(n(r, "removed") > 1. && n(r, "all_collected") > n(r, "collected"));
            assert_eq!(i(r, "turn") == -1, (entry + 49 - 24) % 49 == y);
            assert_eq!(i(r, "far_turn") == -1, (entry + 49 - 12) % 49 == y);
            if y == target {
                let k = match (
                    i(r, "hops"),
                    i(r, "first_in"),
                    i(r, "all_in"),
                    i(r, "all_turn"),
                ) {
                    (24, 24, 24, -1) => 0,
                    (24, -1, 26..=46, 43) => 1,
                    (74, -1, -1, 43) => 2,
                    _ => panic!("unexpected self influence"),
                };
                found[k] += 1;
            }
        }
    }
    assert_eq!(found, [1, 11, 37]);

    // Unchanged contacts share the single-ring solution exactly, so
    // solve only the affected portion of each trajectory again.
    let mut reference = vec![specimen(1, false)];
    for t in 0..48 {
        reference.push(evolve(&reference[t], 1, 1. / 64., 4));
    }
    for (prefix, column) in [("", "first_in"), ("far_", "far_in"), ("all_", "all_in")] {
        for y in 0..49 {
            let mut w = specimen(49, false);
            let mut obs: [Observed; 49] = std::array::from_fn(|_| Observed::default());
            for t in 0..48 {
                let mut next = Vec::with_capacity(1176);
                for (k, p) in w.iter().enumerate() {
                    let x = k % 24;
                    let [left, right] = past(k);
                    let (a, b) = (w[left].a, w[right].b);
                    let old = reference[t][x];
                    let same =
                        a == reference[t][(x + 23) % 24].a && b == reference[t][(x + 1) % 24].b;
                    let v = if same && p.q == old.q && p.p == old.p {
                        reference[t + 1][x]
                    } else {
                        meet(*p, a, b, 1. / 64., 4)
                    };
                    next.push(v);
                    if x != 0 {
                        continue;
                    }
                    let m = &mut obs[k / 24];
                    if !same {
                        m.first.get_or_insert(t as i32);
                    }
                    if t < 24 {
                        continue;
                    }
                    if v.p * v.p + (v.q / 2.).sin().powi(2) > 1. {
                        m.arc += v.q - p.q;
                        if m.arc.abs() >= TAU {
                            m.turn.get_or_insert(t as i32);
                        }
                    } else {
                        m.arc = 0.;
                    }
                    let code = (4096. * v.discharge) as i32;
                    m.payments += i32::from(v.discharge != 0.);
                    m.accepted += i32::from((32..=64).contains(&code.abs()));
                    if t == 39 || t == 44 {
                        m.codes[usize::from(t == 44)] = code;
                    }
                }
                if prefix == "far_" && t == 22 {
                    next[24 * y + 12].p = 0.;
                    next[24 * y + 12].q = 0.;
                }
                if prefix == "all_" || prefix.is_empty() && t == 0 {
                    next[24 * y].a = 0.;
                    next[24 * y].b = 0.;
                }
                w = next;
            }
            for (u, m) in obs.iter().enumerate() {
                let r = &matrix[y * 49 + u];
                let label = prefix.trim_end_matches('_');
                let code = if label.is_empty() { "at" } else { label };
                assert_eq!(
                    i(r, column),
                    m.first.unwrap_or(-1),
                    "{y} to {u} in {column}"
                );
                for (k, v) in [
                    ("turn", m.turn.unwrap_or(-1)),
                    ("paid", m.payments),
                    ("accepted", m.accepted),
                ] {
                    assert_eq!(
                        i(r, &format!("{prefix}{k}")),
                        v,
                        "{y} to {u} in {prefix}{k}"
                    );
                }
                assert_eq!(m.codes, [39, 44].map(|t| i(r, &format!("{code}{t}"))));
            }
        }
    }
}

// Drive two independent contacts with the measured incident amplitudes.
// Check the energy that is still on the last bond at the time of a cut.
fn location(root: &Path) {
    let history = load(root, "rebuild");
    let h = rows(&history);
    let table = load(root, "location");
    for (j, group) in rows(&table).chunks_exact(5).enumerate() {
        let cut = 3 + j;
        for (row, control) in group
            .iter()
            .zip(["intact", "exchange", "phase", "rate", "clear"])
        {
            assert_eq!(i(row, "after"), cut as i32);
            assert_eq!(row["control"], control);
            assert_eq!(i(row, "slots"), 112);
            assert_eq!(i(row, "common"), 39);
            assert_eq!(i(row, "unequal"), -1);
            exact(n(row, "price"), 0.0005115466706683543);
            exact(n(row, "scale"), 1. / 3500.);
            exact(n(row, "draw"), 51. / 64.);
            let left = &h[cut];
            exact(n(row, "q"), n(left, "left_q"));
            exact(n(row, "p"), n(left, "left_rate"));
            let light =
                (n(&h[cut + 1], "left_in").powi(2) + n(&h[cut + 1], "right_in").powi(2)) / 3500.;
            exact(n(row, "flying"), light);
            let motion = (n(left, "left_e") + n(left, "right_e")) / 3500.;
            exact(
                n(row, "removed"),
                if control == "clear" { motion } else { 0. },
            );
            near(
                n(row, "supply"),
                ["final", "unused", "absorbed", "output", "stored", "removed"]
                    .map(|k| n(row, k))
                    .iter()
                    .sum(),
            );
            let mut a = [Point::default(); 2];
            let mut scripts = [vec![], vec![]];
            for (t, r) in h.iter().take(112).enumerate() {
                for (k, key) in ["left_in", "right_in"].into_iter().enumerate() {
                    let x = n(r, key);
                    a[k] = meet(a[k], x, x, 51. / 64., 24);
                    if a[k].discharge.abs() / 3500. >= n(row, "price") {
                        scripts[k].push(format!("{}@{t}", a[k].discharge.signum() as i32));
                    }
                }
                if t == cut {
                    let [l, r] = &mut a;
                    if matches!(control, "phase" | "exchange") {
                        std::mem::swap(&mut l.q, &mut r.q);
                    }
                    if matches!(control, "rate" | "exchange") {
                        std::mem::swap(&mut l.p, &mut r.p);
                    }
                    if control == "clear" {
                        a = [Point::default(); 2];
                    }
                }
            }
            for (key, log) in ["left", "right"].into_iter().zip(scripts) {
                let expected = if log.is_empty() {
                    "-".to_string()
                } else {
                    log.join("|")
                };
                assert_eq!(row[key], expected, "{cut} {control} {key}");
            }
        }
        let pair = |k: usize| (group[k]["left"], group[k]["right"]);
        assert_eq!(pair(0), ("-1@40", "1@45"));
        assert_eq!(pair(1), ("1@45", "-1@40"));
        assert_ne!(pair(2), pair(0));
        assert_ne!(pair(2), pair(1));
        assert_eq!(pair(3), (pair(2).1, pair(2).0));
        assert_eq!(pair(4), ("1@104", "1@104"));
    }
}
