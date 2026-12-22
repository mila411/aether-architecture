#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

use std::f64::consts::PI;
const FILES: &[(&str, usize)] = &[
    ("aliases", 539),
    ("blanks", 27),
    ("blind", 1080),
    ("breaks", 135),
    ("calibration", 1458),
    ("changes", 6),
    ("choices", 12),
    ("crossings", 805),
    ("depth", 4025),
    ("energy", 5400),
    ("episodes", 101),
    ("far", 805),
    ("fit", 18),
    ("grid", 90),
    ("kicks", 288),
    ("legacy", 21),
    ("levels", 4840),
    ("price", 480),
    ("processes", 18),
    ("profiles", 51681),
    ("resolution", 3),
    ("rivals", 15),
    ("scale", 115),
    ("shallow", 4840),
    ("sources", 30),
    ("standing", 640),
    ("taper", 108),
    ("turns", 13),
    ("twins", 63),
];
type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(_: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if x.is_empty() {
        return Err("missing field");
    }
    if matches!(
        k,
        "case" | "mode" | "intervals" | "track" | "marks_a" | "marks_b" | "requests" | "replies"
    ) {
        return Ok(0.);
    }
    if !y.parse::<f64>().is_ok_and(f64::is_finite) {
        return Err("expected finite number");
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

// A position-only recurrence checks both coordinates, the energy
// projection, every island opening and the blank flux independently.
fn motion(root: &Path) {
    let data = load(root, "profiles");
    let mut profiles = table(&data).into_iter();
    let blanks = load(root, "blanks");
    let gaps: Vec<_> = table(&blanks)
        .into_iter()
        .filter(|r| r["case"] == "deep")
        .collect();
    let edges = load(root, "episodes");
    let epochs: Vec<_> = table(&edges)
        .into_iter()
        .filter(|r| r["case"] == "deep")
        .collect();
    assert_eq!((gaps.len(), epochs.len()), (8, 9));
    let (h, dt) = (0.1, 0.025);
    let f = |x: f64| {
        if x.abs() < 4. {
            (x * PI / 8.).cos().powi(2)
        } else {
            0.
        }
    };
    let mut q: Vec<_> = (-960..=960)
        .map(|j| {
            let x = f64::from(j) * h;
            -x * f(x)
        })
        .collect();
    let accel = |a: &[f64], i: usize| (a[i + 1] + a[i - 1] - 2. * a[i]) / (h * h) - a[i].sin();
    let mut prev = q.clone();
    for (j, p) in prev.iter_mut().enumerate().take(1920).skip(1) {
        *p += dt * (dt * accel(&q, j) / 2. - 3. * f((j as f64 - 960.) * h));
    }
    let mut flux = [0.; 8];
    let mut next = q.clone();
    let mut crowns = [(0., 0, 0.); 9];
    let mut drift = 0_f64;
    for t in 0..=3200 {
        let mut energy = 0.;
        let mut walls = 0;
        let mut peak = 0_f64;
        let mut place = 0.;
        for j in 1..1920 {
            next[j] = 2. * q[j] - prev[j] + dt * dt * accel(&q, j);
            let p = (next[j] - prev[j]) / (2. * dt);
            let local = h
                * (0.5 * p * p + 1. - q[j].cos()
                    + ((q[j] - q[j - 1]).powi(2) + (q[j + 1] - q[j]).powi(2)) / (4. * h * h));
            energy += local;
            if t % 10 == 0 && (920..=1240).contains(&j) && j % 2 == 0 {
                let r = profiles.next().unwrap();
                assert_eq!(i(&r, "step"), t);
                close(n(&r, "site"), j as f64 - 960.);
                for (k, v) in [("q", q[j]), ("p", p), ("energy", local)] {
                    assert!((n(&r, k) - v).abs() < 1e-7, "profile {t} {j} {k}");
                }
            }
            walls += usize::from((q[j].abs() >= PI) != (q[j - 1].abs() >= PI));
            if q[j].abs() > peak.abs() {
                peak = q[j];
                place = (j as f64 - 960.) * h;
            }
        }
        energy += ((q[1] * q[1]) + (q[1919] * q[1919])) / (4. * h);
        drift = drift.max((energy - n(&epochs[0], "energy")).abs());
        let active = epochs
            .iter()
            .position(|r| t >= i(r, "begin") && (r["end"] == "-1" || t < i(r, "end")));
        assert_eq!(walls, 2 * usize::from(active.is_some()));
        if let Some(index) = active {
            if peak.abs() > f64::abs(crowns[index].0) {
                crowns[index] = (peak, t, place);
            }
        }
        for (k, r) in gaps.iter().enumerate() {
            if t >= i(r, "begin") && t < i(r, "end") {
                let b = (n(r, "cut") / h).floor() as usize + 960;
                let dq = next[b] + next[b + 1] - q[b] - q[b + 1];
                flux[k] -= dq * (next[b + 1] + q[b + 1] - next[b] - q[b]) / (4. * h);
            }
        }
        std::mem::swap(&mut prev, &mut q);
        std::mem::swap(&mut q, &mut next);
    }
    assert!(profiles.next().is_none());
    close(drift, n(&epochs[0], "max_error"));
    for (r, (peak, t, x)) in epochs.iter().zip(crowns) {
        close(peak, n(r, "q"));
        assert_eq!(t, i(r, "crown"));
        close(x, n(r, "x"));
    }
    for (r, amount) in gaps.iter().zip(flux) {
        close(n(r, "flux"), amount);
    }
    for r in table(&blanks) {
        assert!(n(&r, "margin") > 0. && n(&r, "remainder").abs() <= n(&r, "bound"));
        close(n(&r, "after"), sum(&r, "before flux correction remainder"));
    }
}

// Check the laws and controls directly on their measured rows.
fn controls(root: &Path) {
    for r in table(&load(root, "standing")) {
        let eta = n(&r, "eta");
        let omega = (1. - eta.powi(2)).sqrt();
        let expected = 4. * (eta * (omega * n(&r, "t")).sin() / omega).atan();
        close(n(&r, "exact_peak"), expected);
        assert_eq!(i(&r, "islands"), usize::from(expected.abs() > PI));
        assert!(n(&r, "error_q") < 4. * n(&r, "h").powi(2));
    }
    let grid = load(root, "grid");
    let n_good = table(&grid)
        .iter()
        .filter(|r| {
            i(r, "closed") >= 4
                && i(r, "closed") == i(r, "single")
                && i(r, "closed") == i(r, "forward") + 1
        })
        .count();
    assert_eq!(n_good, 13);
    for r in table(&load(root, "turns")) {
        close(n(&r, "old"), sum(&r, "after removed"));
        if n(&r, "removed") == 0. {
            close(n(&r, "local_error"), 0.)
        }
        match r["mode"] {
            "intact" => close(n(&r, "first_x"), 9.6),
            "reverse" => {
                close(n(&r, "first_x"), 6.8);
                assert!(n(&r, "undo_error") < 1e-10)
            }
            "stagger" => {
                assert!(n(&r, "peak") < 1. && n(&r, "drift") * n(&r, "sub").powi(2) < 1.);
            }
            "quench" | "core" => {
                assert!(sum(&r, "after drift") < 7.99);
                assert_eq!(i(&r, "episodes"), 0);
            }
            _ => {}
        }
    }
    for r in table(&load(root, "sources")) {
        close(n(&r, "input"), sum(&r, "drive other"));
        let floor = 8. * (1. - n(&r, "h").powi(2) / 6.).sqrt();
        match r["case"] {
            "left" | "right" => assert!(sum(&r, "drive max_error") < floor && i(&r, "count") == 0),
            "opposed" => assert!(sum(&r, "drive max_error") / 2. < floor && i(&r, "count") == 0),
            "same" => assert!(n(&r, "peak") > PI),
            _ => {}
        }
    }
    for r in table(&load(root, "taper")) {
        close(n(&r, "drive"), sum(&r, "left right") / 8.);
        close(n(&r, "light"), sum(&r, "drive other"));
        close(n(&r, "final"), sum(&r, "drive drift"));
        if i(&r, "left") == 56
            && i(&r, "right") == 56
            && r["offset"] == "2"
            && r["face"] == "1"
            && r["delay"] == "1.5"
        {
            assert_eq!(
                (i(&r, "closed"), i(&r, "most"), i(&r, "advance")),
                (8, 1, 7)
            );
        }
    }
    for file in ["kicks", "twins"] {
        for r in table(&load(root, file)) {
            let mut last = None;
            let (mut closed, mut advance) = (0, 0);
            for event in r["track"].split('|').filter(|&s| s != "-") {
                let p: Vec<i32> = event.split(':').map(|s| s.parse().unwrap()).collect();
                assert!(p[0] <= p[2] && p[2] < p[1]);
                if let Some((end, x)) = last {
                    assert!(end < p[0]);
                    advance += usize::from(p[3] > x)
                }
                last = Some((p[1], p[3]));
                closed += 1;
            }
            assert_eq!((closed, advance), (i(&r, "closed"), i(&r, "advance")));
        }
    }
    for r in table(&load(root, "scale")) {
        close(n(&r, "native_energy") * 2., n(&r, "scaled_energy"));
        assert_eq!(i(&r, "unequal"), 0);
    }
    for r in table(&load(root, "legacy")) {
        if r["face"] != "0" {
            assert_eq!(2 * i(&r, "old_landing"), i(&r, "distance"))
        }
        if r["face"] == "-1" {
            close(n(&r, "peak"), 0.);
            assert_eq!(r["first"], "-1")
        }
    }
    for r in table(&load(root, "processes")) {
        close(sum(&r, "rest paid discarded"), sum(&r, "drive drift"));
        assert!(n(&r, "margin") > 0. && i(&r, "first") < i(&r, "blank"));
        let dark = r["case"] == "dark";
        assert_eq!(r["requests"].len(), if dark { 1 } else { 2 });
        if !dark {
            assert_eq!(r["requests"], if r["lane"] == "0" { "-+" } else { "+-" });
            assert!(i(&r, "blank") < i(&r, "second"));
        }
        let jobs = r["replies"].matches('!').count();
        assert_eq!(jobs, i(&r, "loads").min(r["requests"].len()));
        let paid = if r["case"] == "open" {
            0.
        } else {
            jobs as f64 / 256.
        };
        close(n(&r, "paid"), paid);
    }
}

type Mark = (bool, f64);
type Models = [(f64, f64, f64); 5];
const LANES: [usize; 5] = [0, 1, 3, 9, 11];

fn coefficients(root: &Path) -> Models {
    let file = load(root, "fit");
    let fits = table(&file);
    let raw = load(root, "calibration");
    let rows = table(&raw);
    for r in &fits {
        let mut orthogonal = [0.; 4];
        let (mut band, mut prior) = (0., 0.);
        let mut errors = vec![];
        for q in rows.iter().filter(|s| s["lane"] == r["lane"]) {
            let sign = n(q, "sign");
            if prior * sign < 0. {
                band += 1.
            }
            prior = sign;
            let angle = (-sign * n(q, "gradient")).atan2(sign * n(q, "rate"));
            let predicted =
                n(r, "intercept") + band * n(r, "pitch") + angle * (n(r, "u") + angle * n(r, "v"));
            let dy = predicted - n(q, "site") / 10.;
            for (e, w) in orthogonal.iter_mut().zip([1., band, angle, angle * angle]) {
                *e += dy * w
            }
            errors.push(dy.abs());
        }
        assert_eq!(errors.len(), 81);
        assert!(orthogonal.iter().all(|e| e.abs() < 1e-8));
        close(n(r, "mean"), errors.iter().sum::<f64>() / 81.);
        close(n(r, "max"), errors.into_iter().fold(0., f64::max));
    }
    LANES.map(|k| {
        let r = one(&fits, |r| i(r, "lane") == k);
        (n(r, "pitch"), n(r, "u"), n(r, "v"))
    })
}

// Enumerate the first lane's translations. For any other lane at most
// its nearest centre can lie within two tolerances of the first.
fn solve(models: Models, a: [Mark; 5], b: [Mark; 5]) -> Option<(f64, f64)> {
    let phases: [(f64, f64); 5] = std::array::from_fn(|j| {
        let (h, u, v) = models[j];
        let f = |(positive, z): Mark| {
            let t = z / 64.;
            t * u + t * t * v + if positive { h } else { 0. }
        };
        (f(b[j]) - f(a[j]), 2. * h)
    });
    let mut result = None;
    for m in -16..=16 {
        let x = phases[0].0 + f64::from(m) * phases[0].1;
        let (mut lo, mut hi) = (-12_f64, 12_f64);
        for (p, h) in phases {
            let centre = p + h * ((x - p) / h).round();
            lo = lo.max(centre - 0.2);
            hi = hi.min(centre + 0.2);
        }
        if lo <= hi {
            let start = if lo * hi <= 0. {
                0.
            } else {
                lo.abs().min(hi.abs())
            };
            assert!(result.is_none());
            result = Some((start, lo.abs().max(hi.abs())));
        }
    }
    result
}
fn check_interval(r: &Row, v: Option<(f64, f64)>) -> bool {
    let d = n(r, "tenths") / 10.;
    if let Some((l, h)) = v {
        assert_eq!(i(r, "components"), 1);
        close(n(r, "lower"), l);
        close(n(r, "upper"), h);
        close(n(r, "width"), h - l);
        close(n(r, "error"), ((h + l) * 0.5 - d).abs());
        let yes = l <= d && d <= h;
        assert_eq!(i(r, "contains"), usize::from(yes));
        yes
    } else {
        assert_eq!((r["components"], r["contains"]), ("0", "0"));
        false
    }
}
/// Weakest moving window in the survey. Rebuild lane 9 from two flashes
/// with a position recurrence, then add the window energies directly.
/// A radius-four cos^4 taper on this pitch sums to 30 by symmetry.
fn weakest_window(r: &Row) {
    let (h, dt) = (0.1, 0.025);
    let (first, last) = (i(r, "first_a"), i(r, "first_b"));
    let (a, b) = (2240 + 160, 2240 + 249);
    let mut prev = vec![0_f64; 4481];
    let mut q = prev.clone();
    let mut next = prev.clone();
    let mut e = prev.clone();
    let (mut lo, mut small, mut gap) = (1_f64, 1_f64, 1_f64);
    let mut step = 0;
    let mut at_start = vec![];
    for t in 0..=last {
        for j in 1..4480 {
            let acc = (q[j - 1] - 2. * q[j] + q[j + 1]) / (h * h) - q[j].sin();
            next[j] = 2. * q[j] - prev[j] + dt * dt * acc;
            if t == 0 || t == 40 {
                let x = j.abs_diff(if t == 0 { 2240 } else { 2255 });
                if x < 40 {
                    let p = (next[j] - prev[j]) / (2. * dt);
                    let gain = (PI * x as f64 / 80.).cos().powi(4);
                    let rate = (p * p + 5. * gain).sqrt();
                    next[j] = q[j] + dt * (rate + 0.5 * dt * acc);
                }
            }
            if t >= first {
                let p = (next[j] - prev[j]) / (2. * dt);
                e[j] = h * (0.5 * p * p + 1. - q[j].cos())
                    + ((q[j] - q[j - 1]).powi(2) + (q[j + 1] - q[j]).powi(2)) / (4. * h);
            }
        }
        if t <= first {
            assert_eq!(q[a].abs() >= PI, t == first)
        }
        assert_eq!(q[b].abs() >= PI, t == last);
        if t >= first {
            e[0] = q[1].powi(2) / (4. * h);
            e[4480] = q[4479].powi(2) / (4. * h);
            let sum = e.iter().sum::<f64>();
            let at =
                a + ((b - a) as f64 * (t - first) as f64 / (last - first) as f64).round() as usize;
            let portion = |j: usize, w: usize| {
                e[j.saturating_sub(w)..=(j + w).min(4480)]
                    .iter()
                    .sum::<f64>()
                    / sum
            };
            let share = portion(at, 30);
            if lo > share {
                lo = share;
                step = t
            }
            small = small.min(portion(at, 10));
            if q.iter().all(|x| x.abs() < PI) {
                gap = gap.min(share)
            }
            if t == first {
                at_start = (0..=4480).map(|j| portion(j, 30)).collect()
            }
            if t == last {
                let fixed = (0..=4480)
                    .map(|j| at_start[j].min(portion(j, 30)))
                    .fold(0., f64::max);
                close(fixed, n(r, "fixed_bound"));
            }
        }
        std::mem::swap(&mut prev, &mut q);
        std::mem::swap(&mut q, &mut next);
    }
    assert_eq!(step, i(r, "weakest_step"));
    close(lo, n(r, "min_wide"));
    close(small, n(r, "min_narrow"));
    close(gap, n(r, "min_empty"));
}

fn concentration(root: &Path, far: &[Row], gaps: &[Row]) {
    let times: BTreeMap<_, _> = far
        .iter()
        .map(|r| ((i(r, "lane"), i(r, "site")), i(r, "step")))
        .collect();
    let data = load(root, "energy");
    let rows = table(&data);
    let mut excludes_fixed = [true; 1080];
    let mut fast = 0;
    let mut empty = 0;
    for (j, r) in rows.iter().enumerate() {
        let idx = j % 1080;
        let (l, x, d) = (LANES[j / 1080], 160 + 5 * (idx / 120), 1 + idx % 120);
        assert_eq!((i(r, "lane"), i(r, "site_a"), i(r, "tenths")), (l, x, d));
        let (a, b) = (times[&(l, x)], times[&(l, x + d)]);
        assert_eq!((i(r, "first_a"), i(r, "first_b")), (a, b));
        assert!(a < b && (a..=b).contains(&i(r, "weakest_step")));
        let count: usize = gaps
            .iter()
            .filter(|g| i(g, "lane") == l && i(g, "begin") > a && i(g, "end") < b)
            .map(|g| 1 + i(g, "end") - i(g, "begin"))
            .sum();
        assert_eq!(count, i(r, "empty_steps"));
        let wide = n(r, "min_wide");
        assert!((0.7119..=1.).contains(&wide));
        assert!((0.0..0.456).contains(&n(r, "min_narrow")));
        if count == 0 {
            close(n(r, "min_empty"), -1.)
        } else {
            assert!((wide.max(0.8215)..=1.).contains(&n(r, "min_empty")));
            empty += 1
        }
        let bound = n(r, "fixed_bound");
        assert!((0.0..=1.).contains(&bound));
        excludes_fixed[idx] &= bound < 0.5;
        if 4 * d > b - a {
            fast += 1;
            assert!(d <= 8)
        }
    }
    assert_eq!(
        (excludes_fixed.iter().filter(|v| **v).count(), fast, empty),
        (520, 32, 5166)
    );
    let r = rows
        .iter()
        .min_by(|a, b| n(a, "min_wide").total_cmp(&n(b, "min_wide")))
        .unwrap();
    assert_eq!((i(r, "lane"), i(r, "site_a"), i(r, "tenths")), (9, 160, 89));
    weakest_window(r)
}

fn ranging(root: &Path) {
    let fit = coefficients(root);
    let file = load(root, "breaks");
    let gaps = table(&file);
    for g in &gaps {
        assert!(i(g, "end") > i(g, "begin") && n(g, "margin") > 0.);
        assert_eq!(i(g, "certified"), i(g, "blank"));
    }
    let file = load(root, "far");
    let far = table(&file);
    concentration(root, &far, &gaps);
    let mut map = BTreeMap::new();
    for r in table(&load(root, "crossings")) {
        let f = one(&far, |s| s["lane"] == r["lane"] && s["site"] == r["site"]);
        for k in ["step", "sign", "bin"] {
            assert_eq!(f[k], r[k]);
        }
        let s = n(f, "sign");
        let z = (-10. * s * n(f, "difference")).atan2(s * n(f, "rate"));
        close((64. * z).round(), n(f, "bin"));
        let count = gaps
            .iter()
            .filter(|g| g["lane"] == r["lane"] && i(g, "end") < i(&r, "step"))
            .count();
        assert_eq!(count, i(&r, "certified"));
        assert!(map
            .insert(
                (i(&r, "lane"), i(&r, "site")),
                ((s > 0., n(f, "bin")), count)
            )
            .is_none());
    }
    let mark = |x| LANES.map(|l| map[&(l, x)].0);
    let mut repeated = 0;
    let mut many = 0;
    for (index, r) in table(&load(root, "blind")).iter().enumerate() {
        let x = i(r, "site_a");
        let y = x + i(r, "tenths");
        assert_eq!((x, y - x), (160 + 5 * (index / 120), 1 + index % 120));
        assert!(check_interval(r, solve(fit, mark(x), mark(y))));
        let v = LANES.map(|l| map[&(l, y)].1 - map[&(l, x)].1);
        if x == 160 && y == 242 {
            assert_eq!(v, [9, 6, 8, 8, 6])
        }
        repeated += usize::from(v.iter().all(|&m| m >= 2));
        many += usize::from(v.iter().all(|&m| m >= 5));
    }
    assert_eq!((repeated, many), (878, 505));
    let parse = |s: &str| -> [Mark; 5] {
        s.split('|')
            .map(|m| {
                assert!(m.starts_with(['p', 'n']));
                (m.starts_with('p'), m[1..].parse().unwrap())
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    };
    let (mut hit, mut wrong, mut empty) = (0, 0, 0);
    for r in table(&load(root, "price")) {
        let (a, b) = (parse(r["marks_a"]), parse(r["marks_b"]));
        assert_eq!(a, mark(160));
        if r["fraction"] == "0" {
            assert_eq!(b, mark(160 + i(&r, "tenths")))
        }
        let y = solve(fit, a, b);
        if check_interval(&r, y) {
            hit += 1
        } else if y.is_none() {
            empty += 1
        } else {
            wrong += 1
        }
    }
    assert_eq!((hit, wrong, empty), (384, 20, 76));
    for r in table(&load(root, "shallow")) {
        assert!(n(&r, "peak") < PI)
    }
    for r in table(&load(root, "depth")) {
        if r["pi_units"] == "1.5" {
            assert_eq!(r["step"], "-1")
        }
    }
    for r in table(&load(root, "levels")) {
        if r["level"] == "0.75" && i(&r, "site") >= 160 {
            let f = one(&far, |s| s["lane"] == r["lane"] && s["site"] == r["site"]);
            assert!(i(&r, "step") < i(f, "step"))
        }
    }
    for file in ["changes", "choices", "resolution", "rivals"] {
        for r in table(&load(root, file)) {
            close(n(&r, "n"), sum(&r, "pending empty many full hit wrong"));
        }
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("fathom", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new("docs/fathom"), name) == load(Path::new(p), name),
                    "different file bytes for {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/fathom"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_fathom [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    motion(root);
    controls(root);
    ranging(root);
    println!("Checked the position recurrence, energy flows, moving windows, interventions, loading, pipe histories, phase fits, gaps and intervals");
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_or_missing_readings() {
        assert!(strict("far", "rate", "0.4", "0.40").is_err());
        assert!(strict("crossings", "bin", "NaN", "NaN").is_err());
        assert!(strict("processes", "requests", "", "").is_err());
        assert!(compare_tables::table(strict, "fit", 1, "a,b\n1,2\n", "a,b\n1\n").is_err());
    }
}
