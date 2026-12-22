#![forbid(unsafe_code)]
//! Independent checks. No simulator crate or common field code.
//! The default policy requires byte identity on top of relation checks.
mod compare_tables;
use std::{collections::BTreeMap, f64::consts::PI, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("alone", 16),
    ("cone", 660),
    ("controls", 166),
    ("cool", 230),
    ("endpoints", 117),
    ("erase", 14),
    ("friction", 328),
    ("holdout", 360),
    ("later", 224),
    ("pair", 32),
    ("parts", 72),
    ("path", 4100),
    ("pilot", 25),
    ("pressure", 76),
    ("processes", 28),
    ("reciprocal", 28),
    ("refine", 216),
    ("scene", 5124),
    ("screen", 868),
    ("shared", 768),
    ("skew", 230),
    ("standing", 216),
    ("stretch", 60),
    ("twins", 28),
];
type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(name: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different field");
    }
    if x.is_empty() {
        return Err("missing field");
    }
    if matches!(
        k,
        "book_a"
            | "book_b"
            | "decision_a"
            | "decision_b"
            | "input"
            | "mode"
            | "action"
            | "side"
            | "status"
            | "parity"
            | "kept"
            | "book"
            | "old"
            | "new"
            | "now"
            | "estimate"
            | "trace"
            | "truth"
            | "retained"
            | "decision"
            | "bare"
            | "corrected"
            | "material"
    ) || (name == "processes" && !matches!(k, "branch" | "turn"))
    {
        return Ok(0.);
    }
    if !x.parse::<f64>().is_ok_and(f64::is_finite) {
        return Err("not finite");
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
        (x - y).abs() < 2e-9 * (1. + x.abs().max(y.abs())),
        "{x} != {y}"
    );
}

type Sizes = [f64; 2];
const NONE: Sizes = [-1.; 2];
fn pair(r: &Row, prefix: &str) -> Sizes {
    ["d", "w"].map(|k| n(r, &format!("{prefix}{k}")))
}
fn fits(x: Sizes, y: Sizes) -> bool {
    x[0] >= 0. && y[0] >= 0. && x.into_iter().zip(y).all(|(a, b)| (a - b).abs() <= 0.2)
}
fn compare(x: Sizes, y: Sizes) -> String {
    if x[0] < 0. || y[0] < 0. {
        return "??".to_owned();
    }
    x.into_iter()
        .zip(y)
        .map(|(a, b)| {
            if b > 1.1 * a {
                '+'
            } else if a > 1.1 * b {
                '-'
            } else {
                '='
            }
        })
        .collect()
}
fn bins(s: &str) -> [f64; 3] {
    let x: Vec<_> = s
        .split('|')
        .map(|q| q.parse::<u16>().unwrap() as f64 / 4096.)
        .collect();
    x.try_into().unwrap()
}
fn quantize([q, p, g]: [f64; 3]) -> String {
    [q, p, g].map(|x| (x * 4096.).round().to_string()).join("|")
}
/// Alternative algebra using the tangent, rather than a twist fraction.
/// Evaluate the two inverse hyperbolic functions with logarithms.
fn read(m: &str) -> (&'static str, Sizes) {
    if m == "_" {
        return ("lost", NONE);
    }
    let [q, v, g] = bins(m);
    if q <= 0. || q >= 2. * PI {
        return ("lost", NONE);
    }
    let u = (q / 4.).tan();
    let pot = 1. - q.cos();
    let h = g * g / pot;
    let e2 = (u * u * (1. + v * v / pot) + h) / (1. + u * u);
    if !(e2 > h && e2 < 1.) {
        return ("lost", NONE);
    }
    let e = e2.sqrt();
    let height = u * (e2 / (e2 - h)).sqrt();
    if height <= 1. {
        return ("off", NONE);
    }
    let distance = ((e + h.sqrt()) / (e - h.sqrt())).ln() / (2. * e);
    (
        "on",
        [
            distance,
            2. * (height + (height * height - 1.).sqrt()).ln() / e,
        ],
    )
}
fn verify_sizes(a: Sizes, b: Sizes) {
    close(a[0], b[0]);
    close(a[1], b[1]);
}
/// Rebuild judgments from the archived local samples, then compare to
/// the independent island edges. A zero event is a summary row only.
fn measurements(root: &Path) {
    for file in [
        "pilot", "screen", "skew", "friction", "cool", "holdout", "controls", "standing",
    ] {
        let s = load(root, file);
        let mut prev = NONE;
        let mut prev_mark = "_";
        let mut count = 0;
        let mut paid = 0.;
        for r in table(&s) {
            let a = pair(&r, "");
            let e = i(&r, "event");
            if e == 0 {
                assert_eq!(i(&r, "contacts"), 0);
                continue;
            }
            let (kind, now) = read(r["now"]);
            assert_eq!(kind, r["estimate"]);
            assert_eq!(
                r["now"],
                quantize(["q", "sqrt_k", "sqrt_g"].map(|k| n(&r, k)))
            );
            verify_sizes(pair(&r, "read_"), now);
            assert_eq!(fits(a, now), r["close"] == "1");
            if file == "standing" {
                let root = n(&r, "root");
                let eta = n(&r, "eta");
                let omega = (1. - eta * eta).sqrt();
                let height = eta * (omega * n(&r, "step") / (4. * root)).sin().abs() / omega;
                close(
                    n(&r, "analytic_w"),
                    if height > 1. {
                        2. * height.acosh() / eta
                    } else {
                        -1.
                    },
                );
                if a[0] >= 0. {
                    close(a[0], n(&r, "wire"))
                }
                continue;
            }
            if e == 1 {
                prev = NONE;
                prev_mark = "_";
                count = 0;
                paid = 0.;
            }
            count += 1;
            assert_eq!(e, count);
            if i(&r, "n_rule") == 1 {
                let (l, u) = (n(&r, "left"), n(&r, "right"));
                let scale = n(&r, "c").sqrt();
                verify_sizes(
                    a,
                    [
                        (n(&r, "site") - (l + u) / 2.).abs() / scale,
                        (u - l) / scale,
                    ],
                );
            } else {
                assert_eq!(a, NONE)
            }
            assert_eq!(compare(prev, a), r["truth"]);
            assert_eq!(compare(read(prev_mark).1, now), r["retained"]);
            assert_eq!(compare(read(r["trace"]).1, now), r["decision"]);
            assert_eq!(
                r["exact"] == "1",
                r["trace"] != "_" && prev_mark == r["trace"]
            );
            paid += n(&r, "debit");
            if e == i(&r, "contacts") {
                close(paid, n(&r, "paid"));
                let heat = if r.contains_key("heat") {
                    n(&r, "heat")
                } else {
                    0.
                };
                assert!((paid - n(&r, "stored") - heat).abs() < 0.002);
                assert!((n(&r, "finish") + heat - n(&r, "begin")).abs() <= n(&r, "drift") + 1e-9)
            }
            prev = a;
            prev_mark = r["now"];
        }
    }
}

fn scores(root: &Path) {
    for (file, drag, expected) in [
        ("screen", "", [700, 174, 28, 143, 17, 72]),
        ("skew", "", [170, 52, 1, 46, 1, 40]),
        ("cool", "", [170, 52, 39, 3, 39, 40]),
        ("holdout", "0", [144, 44, 4, 37, 4, 35]),
        ("holdout", "1.5", [144, 44, 34, 6, 32, 35]),
    ] {
        let s = load(root, file);
        let grid = table(&s);
        let mut counts = [0; 6];
        let mut strict = [0; 6];
        for v in grid.windows(2) {
            let (a, b) = (&v[0], &v[1]);
            if a["id"] != b["id"] || !drag.is_empty() && b["drag"] != drag {
                continue;
            }
            counts[0] += 1;
            if !eligible(a, b) {
                continue;
            }
            let now = b["truth"] == b["decision"];
            let both = a["close"] == "1" && b["close"] == "1";
            counts[1] += 1;
            counts[2] += usize::from(now);
            counts[3] += usize::from(b["decision"] == "??");
            counts[4] += usize::from(both && now);
            counts[5] += usize::from(both && b["truth"] == b["retained"]);
            let accurate = both && now && fits(pair(a, ""), read(b["trace"]).1);
            if n(a, "d").min(n(b, "d")) >= 0.375 {
                let edge = (n(a, "d") - 0.5 * n(a, "w")).min(n(b, "d") - 0.5 * n(b, "w"));
                for (k, yes) in [true, edge > 0., edge > 0.125].into_iter().enumerate() {
                    strict[2 * k] += usize::from(yes);
                    strict[2 * k + 1] += usize::from(yes && accurate);
                }
            }
        }
        assert_eq!(counts, expected);
        if file == "holdout" {
            assert_eq!(
                strict,
                if drag == "0" {
                    [40, 0, 18, 0, 16, 0]
                } else {
                    [40, 31, 18, 13, 16, 11]
                }
            );
        }
    }
    let s = load(root, "holdout");
    let grid = table(&s);
    let mut pairs = [0; 4];
    for k in (0..72).step_by(2) {
        let take = |id| grid.iter().filter(|r| i(r, "id") == id).collect::<Vec<_>>();
        let (x, y) = (take(k), take(k + 1));
        assert_eq!(x.len(), y.len());
        for (a, b) in x.windows(2).zip(y.windows(2)) {
            let is_pair = |p: &[&Row]| eligible(p[0], p[1]);
            if !is_pair(a) || !is_pair(b) {
                continue;
            }
            let same = a.iter().zip(b).all(|(r, s)| {
                ["step", "site", "d", "w", "now"]
                    .iter()
                    .all(|&j| r[j] == s[j])
            });
            if same {
                let pass = |p: &[&Row]| {
                    usize::from(
                        p[0]["close"] == "1"
                            && p[1]["close"] == "1"
                            && p[1]["truth"] == p[1]["decision"],
                    )
                };
                pairs[2 * pass(a) + pass(b)] += 1;
            }
        }
    }
    assert_eq!(pairs, [8, 30, 3, 1]);
}
fn eligible(a: &Row, b: &Row) -> bool {
    n(a, "d") >= 0. && n(b, "d") >= 0. && n(a, "d").max(n(b, "d")) > 0. && i(b, "longest") > 0
}

fn diameter(r: &Row, key: &str) -> Sizes {
    let [d, w] = read(r[key]).1;
    if d < 0. {
        NONE
    } else {
        [2. * d, w]
    }
}
fn match_pair(a: &Row, b: &Row) -> bool {
    let ok = |v: &Row| fits(pair(v, ""), diameter(v, "now"));
    ok(a) && ok(b) && fits(pair(a, ""), diameter(b, "trace")) && b["truth"] == b["decision"]
}
fn shared(root: &Path) {
    let s = load(root, "shared");
    let grid = table(&s);
    for name in ["endpoints", "shared", "refine"] {
        let text = load(root, name);
        for r in table(&text) {
            verify_sizes(diameter(&r, "now"), pair(&r, "read_"));
            verify_sizes(diameter(&r, "trace"), pair(&r, "past_"));
            assert_eq!(compare(pair(&r, "past_"), pair(&r, "read_")), r["decision"]);
            if r.contains_key("energy") {
                close(
                    n(&r, "energy") + n(&r, "heat") - n(&r, "start"),
                    n(&r, "drift"),
                )
            }
        }
    }
    for k in ["0", "1"] {
        let mut counts = [0; 7];
        let mut runs = 0;
        for id in (1..72).step_by(2) {
            let a = grid
                .iter()
                .filter(|r| i(r, "id") == id && r["id"] == r["other"] && r["flip"] == k)
                .collect::<Vec<_>>();
            let mut last: Option<&Row> = None;
            let mut seen = false;
            for group in a.chunks(2) {
                let [r, b] = group else {
                    panic!("missing partner")
                };
                assert_eq!(i(r, "end"), 0);
                assert_eq!(i(b, "end"), 1);
                for col in [
                    "event", "step", "now", "trace", "decision", "longest", "d", "w", "truth",
                ] {
                    assert_eq!(r[col], b[col]);
                }
                assert_eq!(i(r, "site") + i(b, "site"), 704);
                close(
                    n(r, "span"),
                    i(r, "site").abs_diff(i(b, "site")) as f64 / 8.,
                );
                counts[0] += 1;
                counts[1] += usize::from(n(r, "span") == 0.);
                if n(r, "d") >= 0. {
                    counts[2] += 1;
                    close(n(r, "d"), n(r, "span"));
                }
                if let Some(p) = last {
                    assert_eq!(compare(pair(p, ""), pair(r, "")), r["truth"]);
                    if eligible(p, r) {
                        counts[3] += 1;
                        counts[4] += usize::from(r["truth"] == r["decision"]);
                        counts[5] += usize::from(r["decision"] == "??");
                        let pass = match_pair(p, r);
                        counts[6] += usize::from(pass);
                        seen |= pass;
                    }
                }
                last = Some(r);
            }
            runs += usize::from(seen);
        }
        assert_eq!(
            (counts, runs),
            if k == "0" {
                ([180, 9, 89, 44, 32, 6, 30], 17)
            } else {
                ([180, 9, 89, 44, 31, 7, 28], 15)
            }
        );
    }
    let s = load(root, "endpoints");
    let a = table(&s);
    assert!(a
        .iter()
        .filter(|r| r["parity"] == "even")
        .all(|r| i(r, "hits") <= 1));
    let paired = a
        .iter()
        .filter(|r| i(r, "hits") == 2 && i(r, "end") == 0)
        .collect::<Vec<_>>();
    assert_eq!(paired.len(), 29);
    let valid: Vec<_> = paired
        .iter()
        .filter(|r| r["truth"] != "??" && i(r, "longest") > 0)
        .collect();
    assert!(valid.len() == 2 && valid.iter().all(|r| r["decision"] == "??"));

    let s = load(root, "refine");
    let a = table(&s);
    let mut n_checks = 0;
    for pair in a.windows(3) {
        let (p, b) = (&pair[0], &pair[2]);
        if b["id"] == "71" && i(b, "end") == 0 && i(b, "event") >= 5 {
            assert!(eligible(p, b) && match_pair(p, b));
            n_checks += 1;
        }
    }
    assert_eq!(n_checks, 12);
    for r in a
        .iter()
        .filter(|r| r["id"] != r["other"] && r["reflect"] == "0" && i(r, "event") == 2)
    {
        assert_eq!(r["trace"] == "_", n(r, "root") >= 64.);
    }
}

/// A position-only recurrence. At a birth reconstruct the writer's new
/// rate from the actual debit, without reproducing the bank or its decoder.
struct Rotor {
    prior: Vec<f64>,
    here: Vec<f64>,
    next: Vec<f64>,
    rate: Vec<f64>,
}
const N: usize = 705;
const STEP: f64 = 1. / 32.;
fn force(v: &[f64], j: usize) -> f64 {
    64. * (v[j - 1] + v[j + 1] - 2. * v[j]) - v[j].sin()
}
impl Rotor {
    fn initial(rate: f64, bias: f64, skew: f64) -> Self {
        let mut x = Self {
            prior: vec![0.; N],
            here: vec![0.; N],
            next: vec![0.; N],
            rate: vec![0.; N],
        };
        for j in 321..384 {
            let y = (j as f64 - 352.) / 32.;
            let w = 0.5 * (1. + (PI * y).cos());
            x.here[j] = -bias * y * w;
            x.rate[j] = rate * w * (1. + skew * (PI * y).sin());
        }
        for j in 1..N - 1 {
            x.prior[j] = x.here[j] - STEP * x.rate[j] + 0.5 * STEP * STEP * force(&x.here, j);
        }
        x
    }
    fn observe(&mut self, at: Option<&Row>) -> f64 {
        let mut bound = 0_f64;
        let charged = at.map(|r| i(r, "site"));
        for j in 1..N - 1 {
            let a = force(&self.here, j);
            self.next[j] = 2. * self.here[j] - self.prior[j] + STEP * STEP * a;
            let v = (self.next[j] - self.prior[j]) / (2. * STEP);
            self.rate[j] = v;
            if Some(j) == charged {
                let after = (v * v - 2. * n(at.unwrap(), "debit")).sqrt().copysign(v);
                self.next[j] += (after - v) * STEP;
                self.rate[j] = after;
            }
            bound =
                bound.max(self.next[j].abs().max(self.here[j].abs()) + a.abs() * STEP * STEP / 8.);
        }
        PI - bound
    }
    fn glide(&mut self) {
        std::mem::swap(&mut self.here, &mut self.prior);
        std::mem::swap(&mut self.next, &mut self.here);
    }
    fn spring(&self, j: usize) -> f64 {
        let x = self.here[j];
        let left = self.here[j.saturating_sub(1)];
        let right = self.here[(j + 1).min(N - 1)];
        16. * ((x - left).powi(2) + (x - right).powi(2))
    }
    fn inspect(&self, r: &Row, eye: bool, energy: &mut [f64]) {
        let (prefix, num, speed, total) = if eye {
            ("b", "eye", "speed_b", "k_eye")
        } else {
            ("r", "rule", "speed_r", "k_rule")
        };
        let mut edges = vec![];
        let mut high = 0_f64;
        let mut velocity = 0_f64;
        let mut e = 0.;
        for (j, &x) in self.here.iter().enumerate() {
            let v = self.rate[j];
            let share = 0.5 * v * v + 1. - x.cos() + self.spring(j);
            energy[j] += share;
            e += share;
            high = high.max(x.abs());
            velocity = velocity.max(v.abs());
            if j > 0 {
                let u = self.here[j - 1].abs();
                if (u >= PI) != (x.abs() >= PI) {
                    edges.push(j as f64 - 1. + (PI - u) / (x.abs() - u));
                }
            }
        }
        close(e, n(r, total));
        close(high, n(r, &format!("{prefix}_peak")));
        close(velocity, n(r, speed));
        assert_eq!(edges.len(), 2 * i(r, num));
        if let [l, u] = edges[..] {
            close(l, n(r, &format!("{prefix}_min")));
            close(u, n(r, &format!("{prefix}_max")));
        }
    }
}

fn trace(root: &Path) {
    let text = load(root, "path");
    let grid = table(&text);
    let s = load(root, "holdout");
    let visits = table(&s);
    for (id, series) in [3, 39, 63, 71].into_iter().zip(grid.chunks_exact(1025)) {
        let mut by_time = visits.iter().filter(|r| i(r, "id") == id);
        let mut event = by_time.next();
        let v = event.unwrap();
        let mut a = Rotor::initial(n(v, "rule"), 0., 0.);
        let mut b = Rotor::initial(n(v, "eye"), n(v, "bias"), n(v, "skew"));
        let mut paid = 0.;
        let mut heat = 0.;
        let mut gap = 0;
        let mut longest = 0;
        let mut energy = vec![0.; N];
        for (t, r) in series.iter().enumerate() {
            assert_eq!((i(r, "id"), i(r, "step")), (id, t));
            let hit = event.filter(|m| i(m, "step") == t);
            let margin = a.observe(None).min(b.observe(hit));
            let gates: Vec<usize> = (1..N - 1)
                .filter(|&j| {
                    let x = b.here[j].abs();
                    x >= PI
                        && x > b.here[j - 1].abs().max(b.here[j + 1].abs())
                        && b.prior[j - 1..=j + 1].iter().all(|q| q.abs() < PI)
                })
                .collect();
            if let Some(e) = hit {
                let j = i(e, "site");
                assert_eq!(gates, [j]);
                close(a.here[j].abs(), n(e, "q"));
                close(a.rate[j].abs() / 2_f64.sqrt(), n(e, "sqrt_k"));
                close(a.spring(j).sqrt(), n(e, "sqrt_g"));
                if i(e, "event") > 1 {
                    assert_eq!(longest, i(e, "longest"))
                }
                longest = 0;
                paid += n(e, "debit");
                event = by_time.next();
            } else {
                assert!(gates.is_empty())
            }
            if t < 1024 {
                assert_eq!(margin > 0., r["blank"] == "1");
                if margin > 0. {
                    close(margin, n(r, "margin"));
                    gap += 1;
                    longest = longest.max(gap)
                } else {
                    gap = 0
                }
            }
            close(paid, n(r, "paid"));
            assert!(n(r, "heat") >= heat);
            heat = n(r, "heat");
            energy.fill(0.);
            a.inspect(r, false, &mut energy);
            b.inspect(r, true, &mut energy);
            let total = energy.iter().sum::<f64>();
            close(total + n(r, "motion") + heat - n(v, "begin"), n(r, "drift"));
            assert!(n(r, "drift").abs() < 0.06);
            let hottest = energy
                .windows(49)
                .map(|z| z.iter().sum::<f64>())
                .fold(0., f64::max);
            close(hottest / total, n(r, "hottest"));
            a.glide();
            b.glide();
        }
        assert!(event.is_none());
    }
}

fn deformation(root: &Path) {
    let s = load(root, "pair");
    let pairs = table(&s);
    let mut matched = 0;
    for p in pairs.chunks_exact(2) {
        let (a, b) = (&p[0], &p[1]);
        for key in ["at", "step", "work", "root", "dt", "book_a", "book_b"] {
            assert_eq!(a[key], b[key]);
        }
        assert_eq!((a["truth"], b["truth"]), ("+=", "=-"));
        matched += usize::from(a["bin_a"] == b["bin_a"] && a["bin_b"] == b["bin_b"]);
        for r in p {
            assert_eq!(r["truth"], compare(pair(r, "old_"), pair(r, "")));
            assert!(n(r, "low") > 0. && n(r, "pointwise") == 0. && r["clear"] == "1");
            verify_sizes(
                pair(r, ""),
                [
                    (n(r, "x_a") - n(r, "x_b")).abs(),
                    (n(r, "x_r") - n(r, "x_l")).abs(),
                ],
            );
        }
    }
    assert_eq!(matched, 9);
    let s = load(root, "reciprocal");
    let v = table(&s);
    for p in v.chunks_exact(2) {
        let (a, b) = (&p[0], &p[1]);
        for r in p {
            close(n(r, "work"), 426.59375);
            assert!(n(r, "low") > 0. && i(r, "clear") == 1 && n(r, "drift").abs() < 0.10);
            assert_eq!(r["truth"], compare(pair(r, "old_"), pair(r, "")));
            assert_eq!(r["a_step"], r["b_step"]);
            for end in ["a", "b"] {
                let log = &r[format!("book_{end}").as_str()];
                assert_eq!(log.split('/').count(), 5);
                let (echo, now) = log.rsplit('/').next().unwrap().split_once('~').unwrap();
                assert_eq!(
                    compare(read(echo).1, read(now).1),
                    r[format!("decision_{end}").as_str()]
                );
                close(
                    (4096. * n(r, &format!("foot_{end}"))).round(),
                    n(r, &format!("bin_{end}")),
                );
            }
            if n(r, "beta") == 0. {
                let base = pairs
                    .iter()
                    .find(|q| q["mode"] == r["mode"] && q["at"] == r["at"] && q["root"] == "8")
                    .unwrap();
                verify_sizes(pair(r, ""), pair(base, ""));
                assert_eq!(r["book_a"], base["book_a"]);
            }
        }
        let beta = n(a, "beta");
        assert_eq!(a["book_a"] == b["book_a"], beta < 1.);
        assert_eq!(a["book_b"] == b["book_b"], beta < 0.5);
        if beta <= 0.0625 {
            assert_eq!((a["truth"], b["truth"]), ("+=", "=-"));
            assert_eq!((a["bin_a"], a["bin_b"]), (b["bin_a"], b["bin_b"]));
        }
        if beta == 0.0625 {
            let equal = |k| {
                (n(a, "foot_b") * 2_f64.powi(k)).round() == (n(b, "foot_b") * 2_f64.powi(k)).round()
            };
            assert_eq!([15, 16, 17].map(equal), [false, a["sub"] == "1", false]);
        }
    }
    let s = load(root, "stretch");
    let audit = table(&s);
    assert_eq!(audit.iter().filter(|r| r["status"] == "fold").count(), 2);
    for r in &audit {
        if r["status"] == "fold" {
            assert!(n(r, "low") <= 0. && r["truth"] == "??");
            continue;
        }
        assert!(n(r, "low") > 0.);
        assert_eq!(r["truth"], compare(pair(r, "prior_"), pair(r, "")));
        if n(r, "coupling") == 0. {
            let expected = 1. + n(r, "flow") * (n(r, "step") / n(r, "sub") - 704.) / 76.;
            close(n(r, "scale"), expected);
            verify_sizes(pair(r, ""), pair(r, "native_").map(|x| x * expected))
        }
    }
    let s = load(root, "pressure");
    let test = table(&s);
    for sub in [1, 2] {
        let wings = audit
            .iter()
            .filter(|r| n(r, "coupling") == 0. && i(r, "sub") == sub && n(r, "flow").abs() == 0.5)
            .collect::<Vec<_>>();
        assert_eq!(wings.len(), 2);
        let (a, b) = (wings[0], wings[1]);
        for k in ["trace", "now", "work", "decision"] {
            assert_eq!(a[k], b[k])
        }
        assert_eq!((a["truth"], b["truth"]), ("--", "++"));
        let mut result = [[0; 3]; 2];
        let mut remote = vec![];
        for r in test.iter().filter(|r| i(r, "sub") == sub) {
            let beta = n(r, "beta");
            let truth = compare(pair(r, "old_"), pair(r, ""));
            assert_eq!(r["truth"], truth);
            for (k, field) in ["bare", "corrected", "material"].iter().enumerate() {
                let sizes = |key: &str| {
                    if r[key] == "_" {
                        return NONE;
                    }
                    let [d, w, ratio] = bins(r[key]);
                    if w == 0. || ratio == 0. {
                        return NONE;
                    }
                    let f = match k {
                        0 => 1.,
                        1 => ratio,
                        _ => ratio / ((ratio - 1.) * beta).exp().sqrt(),
                    };
                    [d * f, w * f]
                };
                if k == 1 {
                    verify_sizes(sizes("new"), pair(r, "est_"));
                }
                assert_eq!(compare(sizes("old"), sizes("new")), r[field]);
                if beta == 0. && r[field] == truth {
                    result[usize::from(r["mode"] == "pulse")][k] += 1
                }
            }
            if beta == 0. && r["offset"] == "-19" {
                remote.push(r)
            }
        }
        assert_eq!(result, [[1, 5, 5], [4, 2, 2]]);
        assert_eq!(remote.len(), 2);
        for k in ["old", "new"] {
            assert_eq!(remote[0][k], remote[1][k]);
        }
        assert_eq!((remote[0]["truth"], remote[1]["truth"]), ("++", "+-"));
    }
}
fn communication(root: &Path) {
    let s = load(root, "cone");
    let trials = table(&s);
    for r in &trials {
        close(n(r, "work"), 18.5 * n(r, "strength").powi(2));
        assert_eq!((r["trace"], r["now"]), ("4569|516|2758", "1505|649|931"));
        if n(r, "d") >= 0. {
            let l = n(r, "left");
            let u = n(r, "right");
            verify_sizes(
                pair(r, ""),
                [(n(r, "site") - (l + u) / 2.).abs() / 8., (u - l) / 8.],
            );
        }
    }
    let s = load(root, "twins");
    let t = table(&s);
    for pair2 in t.chunks_exact(2) {
        let (a, b) = (&pair2[0], &pair2[1]);
        for k in [
            "now", "trace", "work", "birth", "side", "sub", "site", "decision",
        ] {
            assert_eq!(a[k], b[k]);
        }
        assert_eq!(a["truth"], "+=");
        assert_eq!(b["truth"], if a["side"] == "left" { "+-" } else { "=-" });
        for r in [a, b] {
            assert_eq!(compare(pair(r, "was_"), pair(r, "")), r["truth"]);
            close(n(r, "work"), 462.5);
            assert!(n(r, "star") < 1e-14 && n(r, "pointwise") == 0.);
        }
    }
    let s = load(root, "processes");
    let logs = table(&s);
    for mode in ["held", "fresh"] {
        let side = |b: &str| {
            logs.iter()
                .filter(|r| r["mode"] == mode && r["branch"] == b)
                .collect::<Vec<_>>()
        };
        let (a, b) = (side("0"), side("1"));
        assert_eq!((a.len(), b.len()), (7, 7));
        for (x, y) in a.iter().zip(&b).take(6) {
            for k in [
                "turn",
                "right",
                "left",
                "to_left",
                "to_right",
                "right_reply",
                "left_reply",
            ] {
                assert_eq!(x[k], y[k])
            }
        }
        for end in ["left", "right"] {
            assert_ne!(a[6][end], b[6][end]);
            for v in [&a, &b] {
                let to = if end == "left" { "to_right" } else { "to_left" };
                let mut seen = vec![];
                for (ix, r) in v.iter().enumerate() {
                    assert_eq!(i(r, "turn"), ix + 1);
                    if mode == "fresh" {
                        seen.clear()
                    }
                    seen.push(r[end]);
                    assert_eq!(seen.join("/"), r[to]);
                }
                let sixth = v[5];
                let z = t
                    .iter()
                    .find(|q| q["side"] == end && q["sub"] == "1" && q["branch"] == sixth["branch"])
                    .unwrap();
                assert_eq!(sixth[end], format!("{}~{}", z["trace"], z["now"]));
                assert_eq!(sixth[format!("target_{end}").as_str()], z["truth"]);
                assert_eq!(sixth[format!("{end}_reply").as_str()], "+-");
                assert_eq!(v[6][format!("{end}_reply").as_str()], "??");
            }
        }
    }
}

fn absence(root: &Path) {
    let s = load(root, "parts");
    let data = table(&s);
    for g in data.chunks_exact(4) {
        let [a, b, c, d] = g else { unreachable!() };
        assert_eq!(
            [a, b, c, d].map(|r| r["kept"]),
            ["both", "own", "other", "older"]
        );
        close(n(a, "removed"), 0.);
        close(n(b, "removed") + n(c, "removed"), n(d, "removed"));
        let mut errors = [0_f64; 4];
        for k in ["q0", "p0", "q1", "p1", "q2", "p2", "q3", "p3"] {
            assert!((n(a, k) + n(d, k) - n(b, k) - n(c, k)).abs() < 1e-14);
            for (idx, v) in g.iter().enumerate() {
                errors[idx] = errors[idx].max((n(a, k) - n(v, k)).abs());
            }
        }
        for (r, e) in g.iter().zip(errors) {
            close(e, n(r, "peak_delta"))
        }
        if a["id"] == "71" && a["event"] == "6" && a["flip"] == "0" {
            assert_eq!(a["trace"], b["trace"]);
            assert_eq!(c["trace"], "_");
            assert_ne!(a["trace"], d["trace"]);
            assert_eq!(a["decision"], d["decision"]);
        }
    }
    let s = load(root, "later");
    let more = table(&s);
    let text = load(root, "alone");
    let turns = table(&text);
    for g in turns.chunks_exact(2) {
        let (a, b) = (&g[0], &g[1]);
        assert_eq!((a["turn"], b["turn"]), ("0", "1"));
        for k in [
            "id", "root", "dt", "at", "book", "step", "decision", "trace", "now", "read_d",
            "read_w", "site",
        ] {
            assert_eq!(a[k], b[k]);
        }
        assert_eq!(b["other_count"], if b["id"] == "71" { "0" } else { "1" });
        assert_eq!(b["partner"], "-1");
        assert_eq!(b["truth"], "??");
        assert_eq!(
            a["book"].split('/').count(),
            if a["id"] == "71" { 6 } else { 4 }
        );
        assert_eq!(a["decision"], compare(pair(a, "was_"), pair(a, "")));
        assert_eq!(n(b, "work"), 0.);
        assert_eq!(n(b, "pointwise"), 0.);
        for r in g {
            let lag = |side: &str| {
                more.iter()
                    .find(|v| {
                        v["end"] == side
                            && v["order"] == "1"
                            && ["id", "root", "dt", "at", "turn"]
                                .iter()
                                .all(|&k| v[k] == r[k])
                    })
                    .unwrap()
            };
            assert_eq!(lag("0")["step"], r["step"]);
            assert_eq!(lag("0")["trace"], r["trace"]);
            let t = i(lag("1"), "step");
            if r["other_first"] == "-1" {
                assert!(t as f64 * n(r, "dt") > 32.)
            } else {
                assert_eq!(t, i(r, "other_first"))
            }
        }
    }
    let first: Vec<_> = more
        .iter()
        .filter(|r| r["turn"] == "1" && r["end"] == "0" && r["order"] == "1")
        .collect();
    assert_eq!(first.len(), 16);
    for r in &first {
        for order in ["1", "2"] {
            let get = |turn: &str| {
                more.iter()
                    .find(|v| {
                        v["turn"] == turn
                            && v["end"] == "0"
                            && v["order"] == order
                            && ["id", "root", "dt", "at"].iter().all(|&k| v[k] == r[k])
                    })
                    .unwrap()
            };
            let (a, b) = (get("0"), get("1"));
            assert_eq!(a["now"], b["now"]);
            assert_eq!(a["trace"] == b["trace"], order == "1" || a["id"] == "71");
        }
    }
    for group in table(&load(root, "erase")).chunks_exact(7) {
        let [a, b, c, d, body, eye, both] = group else {
            unreachable!()
        };
        close(n(b, "removed"), n(a, "record"));
        for r in [b, c, d] {
            assert_eq!(
                (r["first"], r["site"], r["now"]),
                (a["first"], a["site"], a["now"])
            );
        }
        assert_eq!(c["trace"], "_");
        assert_eq!(n(c, "removed"), 0.);
        assert_eq!(body["trace"], a["trace"]);
        assert_eq!(body["now"], "0|0|0");
        assert_eq!((eye["hits"], both["hits"]), ("0", "0"));
    }

    let s = load(root, "scene");
    let scene = table(&s);
    let t = load(root, "shared");
    let two = table(&t);
    for (g, section) in scene.chunks_exact(1281).enumerate() {
        let id = [71, 71, 3, 3][g];
        let turn = g % 2;
        for (time, r) in section.iter().enumerate() {
            assert_eq!((i(r, "id"), i(r, "turn"), i(r, "step")), (id, turn, time));
            for prefix in ["r", "a", "b"] {
                let col = |key: &str| n(r, &format!("{prefix}_{key}"));
                assert_eq!(col("n") == 1., col("peak") >= PI);
                if col("n") == 0. {
                    assert_eq!(col("left"), -1.);
                    assert_eq!(col("right"), -1.)
                } else {
                    assert!(col("left") <= col("at") && col("at") <= col("right"))
                }
            }
            if time <= 1024 && turn == 0 && r["gate_a"] != "-1" {
                let m = two
                    .iter()
                    .find(|q| {
                        i(q, "id") == id
                            && i(q, "other") == id
                            && q["flip"] == "0"
                            && q["end"] == "0"
                            && i(q, "step") == time
                    })
                    .unwrap();
                assert_eq!(r["input"], format!("{}~{}", m["trace"], m["now"]));
                if n(m, "d") > 0. {
                    close((n(r, "gate_a") - n(r, "gate_b")).abs() / 8., n(m, "d"));
                    assert!(((n(r, "r_right") - n(r, "r_left")) / 8. - n(m, "w")).abs() < 2e-8);
                }
            }
        }
    }
    for r in more
        .iter()
        .filter(|r| r["root"] == "8" && r["dt"] == "0.03125" && ["510", "957"].contains(&r["at"]))
    {
        let g = if r["id"] == "71" { 0 } else { 2 };
        let cell = &scene[(g + i(r, "turn")) * 1281 + i(r, "step")];
        assert_eq!(
            cell[if r["end"] == "0" { "gate_a" } else { "gate_b" }],
            r["site"]
        );
        if r["end"] == "0" {
            assert_eq!(cell["input"], format!("{}~{}", r["trace"], r["now"]))
        }
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("span", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new("docs/span"), name) == load(Path::new(p), name),
                    "different file bytes for {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/span"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_span [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    measurements(root);
    scores(root);
    shared(root);
    trace(root);
    deformation(root);
    communication(root);
    absence(root);
    println!("Verified selected mechanical, observational and process relations");
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fail_on_missing_columns_or_nonfinite_samples() {
        assert!(strict("path", "step", "nan", "nan").is_err());
        assert!(strict("parts", "kept", "", "").is_err());
        assert!(strict("alone", "trace", "_", "0|0|0").is_err());
        assert!(compare_tables::table(strict, "path", 1, "q,p\n1,2\n", "q,p\n1\n").is_err());
    }
}
