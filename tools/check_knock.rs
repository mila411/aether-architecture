#![forbid(unsafe_code)]
//! Standalone checks for Knock. No simulation crate or shared field equations.
//! Reconstruct the nine autonomous paths on a periodic array, including
//! the two interventions, from the equations in FIELD.md alone.
mod compare_tables;
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::{FRAC_PI_2, TAU},
    fs,
    path::Path,
    process::ExitCode,
};

const FILES: &[(&str, usize)] = &[
    ("again", 162),
    ("balance", 180),
    ("beams", 198),
    ("cause", 764),
    ("census", 56),
    ("challenge", 144),
    ("closed", 624),
    ("examples", 32),
    ("exchange", 121),
    ("faults", 264),
    ("first", 648),
    ("flight", 36),
    ("fresh", 8),
    ("grid", 72),
    ("handoff", 990),
    ("intercept", 120),
    ("interval", 32),
    ("inverse", 72),
    ("letters", 192),
    ("loop_path", 768),
    ("material", 162),
    ("opening", 210),
    ("precision", 32),
    ("prior", 48),
    ("probe", 1152),
    ("processes", 40),
    ("rays", 40),
    ("relay", 1782),
    ("renewal", 1152),
    ("repeat", 162),
    ("sever", 777),
    ("signs", 60),
    ("silence", 260),
    ("surface", 3072),
    ("train_path", 2304),
    ("tune", 94),
    ("twins", 288),
    ("voices", 260),
];

fn strict(name: &str, key: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y || x.is_empty() {
        return Err("missing or different value");
    }
    let symbol = matches!(
        key,
        "cut"
            | "mode"
            | "kind"
            | "label"
            | "change"
            | "a_class"
            | "b_class"
            | "case"
            | "sign"
            | "word"
            | "writer_in"
            | "writer_out"
            | "reader_in"
            | "reader_out"
            | "rule"
            | "inputs"
            | "outputs"
            | "verdict"
            | "judgement"
    ) && !(key == "cut" && matches!(name, "cause" | "intercept"));
    if symbol
        || (matches!(name, "again" | "rays" | "renewal") && matches!(key, "source" | "other"))
        || (name != "examples" && key == "read")
    {
        return Ok(0.);
    }
    for v in x.split('|') {
        if !v.parse::<f64>().is_ok_and(f64::is_finite) {
            return Err("expected finite number");
        }
    }
    Ok(0.)
}
type Row<'a> = BTreeMap<&'a str, &'a str>;
fn load(p: &Path, key: &str) -> String {
    fs::read_to_string(p.join(format!("{key}.csv"))).unwrap()
}
fn rows(csv: &str) -> Vec<Row<'_>> {
    let mut lines = csv.lines();
    let cols = lines.next().unwrap().split(',');
    lines
        .map(|s| cols.clone().zip(s.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    r[k].parse().unwrap()
}
fn i(r: &Row, k: &str) -> i32 {
    r[k].parse().unwrap()
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 2e-9 * (1. + a.abs().max(b.abs())),
        "{a} differs from {b}"
    )
}
fn code(x: f64) -> i32 {
    (4096. * x).round() as i32
}

fn light(root: &Path) {
    let f = load(root, "first");
    for r in rows(&f) {
        near(n(&r, "energy"), energy(n(&r, "q"), n(&r, "p")));
        if n(&r, "energy") > 1. {
            near(n(&r, "turns"), n(&r, "q") / TAU);
        }
        near(n(&r, "inside") + n(&r, "flight") + n(&r, "collected"), 4.);
        if i(&r, "slot") == 11 {
            assert_eq!([n(&r, "deposit"), n(&r, "flight")], [4., 0.]);
        }
    }
    for name in ["opening", "beams", "material"] {
        for r in rows(&load(root, name)) {
            near(
                n(&r, "offered"),
                n(&r, "collected") + n(&r, "bound") + n(&r, "flying"),
            );
            if name == "opening" {
                let aligned = (i(&r, "bonds") + i(&r, "delay")) % 2 == 0;
                match r["kind"] {
                    "half" => assert!(i(&r, "turned") > 0),
                    "pair" => assert_eq!(i(&r, "turned") > 0, aligned),
                    "wide" => assert!(i(&r, "site") > 0),
                    "empty" | "off" | "opposite" | "single" => assert_eq!(i(&r, "site"), -1),
                    _ => panic!("unknown drive"),
                }
            }
            if name == "beams" {
                let a = n(&r, "a");
                let kick = 0.5 * a.powi(3) / (1. + a.powi(4) / 16.);
                near(n(&r, "first_deposit"), kick * kick);
            }
        }
    }
    let samples = load(root, "probe");
    let delta: Vec<_> = rows(&samples)
        .iter()
        .filter(|r| r["mode"] == "full")
        .map(|r| i(r, "new_span") - i(r, "old_span"))
        .collect();
    assert_eq!(
        (delta.iter().min(), delta.iter().max()),
        (Some(&-12), Some(&9))
    );
    let mut counts = [0; 5];
    for r in rows(&load(root, "cause")) {
        assert_eq!(i(&r, "hit") - i(&r, "sent"), 11);
        assert_eq!(i(&r, "deadline") - i(&r, "hit"), 11);
        let effect = code(n(&r, "cut")) != code(n(&r, "actual"));
        assert_eq!(i(&r, "effect"), i32::from(effect));
        let strong = i(&r, "turn") >= 0
            && i(&r, "turn") < i(&r, "sent")
            && n(&r, "old") > 1.
            && (i(&r, "death_by_deadline") == -1 || i(&r, "death_by_deadline") >= i(&r, "hit"))
            && i(&r, "contact") == 1
            && effect;
        assert_eq!(i(&r, "strong"), i32::from(strong));
        near(n(&r, "work"), n(&r, "omitted") - n(&r, "load"));
        if r["mode"] == "full" {
            let early = i(&r, "early");
            counts[0] += 1;
            counts[1] += i32::from((0..i(&r, "hit")).contains(&early));
            counts[2] += i32::from((0..i(&r, "deadline")).contains(&early));
            counts[3] += i32::from(strong);
            counts[4] += i32::from(strong && n(&r, "work") > 0.);
        }
    }
    assert_eq!(counts, [382, 191, 202, 73, 37]);
}

fn histories(root: &Path) {
    for name in ["grid", "inverse"] {
        let file = load(root, name);
        let table = rows(&file);
        let mut cases = BTreeSet::new();
        for r in &table {
            assert!(cases.insert((r["site"], r["exposure"], r["gain"])));
        }
        for (gain, mixed) in [(16, 9501), (64, 674), (256, 87), (4096, 0)] {
            let total = |key| {
                table
                    .iter()
                    .filter(|r| i(r, "gain") == gain)
                    .map(|r| i(r, key))
                    .sum::<i32>()
            };
            assert_eq!((total("total"), total("turned")), (50778, 16746));
            assert_eq!(total("pairs"), if name == "grid" { 0 } else { mixed });
            if name == "grid" {
                assert_eq!(total("active"), 0)
            }
        }
    }
    let examples = load(root, "examples");
    for pair in rows(&examples).chunks_exact(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert_eq!((a["label"], b["label"]), ("active", "remnant"));
        for key in ["site", "exposure", "gain", "code"] {
            assert_eq!(a[key], b[key]);
        }
        assert_ne!(a["code"], a["dark_code"]);
        assert_eq!(b["code"], b["dark_code"]);
        assert!(n(a, "work") > 0. && n(a, "extra") > 0. && n(b, "dark_work") > 0.);
        for r in [a, b] {
            let active = r["label"] == "active";
            assert!(i(r, "turn") >= 0);
            assert_eq!(i(r, "stopped") == 0, active);
            assert_eq!(n(r, "start") > 1., active);
            assert_eq!(n(r, "impact") > 1., active);
            near(n(r, "extra"), n(r, "work") - n(r, "dark_work"));
            for (raw, k) in [
                ("read", "code"),
                ("dark", "dark_code"),
                ("reverse", "reverse_code"),
            ] {
                let bins = r[raw]
                    .split('|')
                    .map(|v| (v.parse::<f64>().unwrap() * n(r, "gain")).round() as i32)
                    .collect::<Vec<_>>();
                assert_eq!(bins.len() as i32, 4 * i(r, "site") - 2);
                assert_eq!(
                    bins,
                    r[k].split('|')
                        .map(|v| v.parse::<i32>().unwrap())
                        .collect::<Vec<_>>()
                );
            }
        }
    }
    for r in rows(&load(root, "precision")) {
        let fitted = i(&r, "fit") == 1 || i(&r, "sub") == 4;
        assert_eq!(i(&r, "gain"), if fitted { 3 } else { 2 });
        if fitted {
            assert!(n(&r, "delta") < 1e-10);
        }
    }
    for r in rows(&load(root, "interval")) {
        assert_eq!(
            (i(&r, "first"), i(&r, "first_below"), i(&r, "overlap")),
            (2, -1, 42)
        );
    }
    for r in rows(&load(root, "tune")) {
        if r["kind"] == "fitted" {
            assert_eq!(i(&r, "bin4096"), 3);
        }
    }
    for r in rows(&load(root, "flight")) {
        if i(&r, "t") == 0 && r["mode"] == "ask" {
            assert_eq!(i(&r, "bin_a"), 1014);
            assert!(n(&r, "flight") > 0.)
        }
    }
}

fn decisions(root: &Path) {
    let csv = load(root, "twins");
    let mut tapes = BTreeMap::new();
    for r in rows(&csv) {
        let key = (r["world"], r["mode"]);
        let tape = tapes.entry(key).or_insert_with(Vec::<[i32; 4]>::new);
        assert_eq!(tape.len() as i32, i(&r, "slot"));
        let v = ["offer_a", "offer_b", "got_a", "got_b"].map(|k| code(n(&r, k)));
        assert_eq!([v[2], v[3]], [i(&r, "code_a"), i(&r, "code_b")]);
        tape.push(v);
        if r["mode"] == "question" {
            assert!(n(&r, "first_q") > TAU && n(&r, "first_e") > 1.);
            if i(&r, "slot") == 0 {
                assert_eq!(n(&r, "e") > 1., r["world"] == "0");
                near(n(&r, "e") + n(&r, "removed") + n(&r, "collected"), 128.);
            }
            if i(&r, "slot") == 1 && r["world"] == "0" {
                near(n(&r, "target_a"), -n(&r, "out_b"));
                near(n(&r, "e"), n(&r, "after"));
            }
            if r["world"] == "1" && i(&r, "slot") == 0 {
                assert_eq!(n(&r, "target_a"), 0.);
                near(n(&r, "out_b"), -n(&r, "offer_a"));
            }
        }
    }
    let echo = |w, kind, t: usize| tapes[&(w, kind)][t][2];
    for w in ["0", "1"] {
        assert_eq!(
            &tapes[&(w, "question")][..3],
            &[[-1014, 0, 0, 0], [0; 4], [0, 0, 1014, 0]]
        );
        assert_eq!(echo(w, "erase", 2), 0);
    }
    assert_eq!([echo("0", "dark", 2), echo("1", "dark", 2)], [0, 1014]);
    assert_eq!(
        [echo("0", "reverse", 2), echo("1", "reverse", 2)],
        [-1014, 1014]
    );
    assert_eq!(
        [echo("0", "question", 3), echo("1", "question", 3)],
        [0, 1089]
    );
    let mut seen = BTreeSet::new();
    let mut replacements = 0;
    for r in rows(&load(root, "processes")) {
        let (w, m, rule) = (r["world"], r["mode"], r["rule"]);
        assert!(seen.insert((w.to_owned(), m.to_owned(), rule.to_owned())));
        let tape = &tapes[&(w, m)];
        let ins: Vec<_> = r["inputs"]
            .split('/')
            .map(|s| {
                s.split_whitespace()
                    .map(|v| v.parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect();
        let outs: Vec<_> = r["outputs"].split('/').collect();
        assert_eq!(ins.len(), outs.len());
        for (t, line) in ins.iter().enumerate() {
            if t < tape.len() {
                assert_eq!(line, &tape[t]);
            } else {
                assert_eq!((w, m), ("0", "dark"));
                assert_eq!(line, &[0; 4]);
            }
        }
        let first = ins.iter().position(|v| v[2..] != [0, 0]);
        let (decision, verdict) = match first {
            None => {
                assert_eq!(ins.len(), 96);
                (-1, "wait")
            }
            Some(t) => {
                let end = t + usize::from(rule == "listen");
                assert_eq!(ins.len(), end + 1);
                let value = match rule {
                    "trust" => "keep",
                    "renew" => "replace",
                    "abstain" => "?",
                    "listen" => {
                        if ins[end][2..] == [0, 0] {
                            "keep"
                        } else {
                            "replace"
                        }
                    }
                    "echo" => {
                        if ins[0][0] != 0 && ins[t][2..] == [-ins[0][0], 0] {
                            "keep"
                        } else {
                            "replace"
                        }
                    }
                    _ => panic!("unknown rule"),
                };
                (end as i32, value)
            }
        };
        assert!(outs[..outs.len() - 1].iter().all(|s| *s == "wait"));
        assert_eq!(outs.last(), Some(&verdict));
        assert_eq!((i(&r, "decision"), r["verdict"]), (decision, verdict));
        let truth = match (w, verdict) {
            ("0", "keep") | ("1", "replace") => "right",
            (_, "wait" | "?") => "open",
            _ => "wrong",
        };
        assert_eq!(truth, r["judgement"]);
        near(
            n(&r, "old") + n(&r, "probe"),
            ["prior_out", "dump", "out", "remaining"]
                .map(|k| n(&r, k))
                .iter()
                .sum(),
        );
        near(
            n(&r, "added"),
            n(&r, "fresh_out") + n(&r, "fresh_remaining"),
        );
        if verdict == "replace" {
            replacements += 1;
            assert_eq!(i(&r, "start"), decision + 1);
            near(n(&r, "added"), 4.015625);
            assert_eq!(r["read"], "+");
            assert!(i(&r, "birth") < i(&r, "turn") && i(&r, "turn") < i(&r, "death"));
        } else {
            assert_eq!(n(&r, "added"), 0.)
        }
        if m == "question" {
            let length = if verdict == "replace" {
                i(&r, "death") - i(&r, "birth")
            } else {
                0
            };
            assert_eq!(i(&r, "both"), if w == "0" { length } else { 0 });
            assert_eq!(i(&r, "neither"), if w == "1" { 96 - length } else { 0 });
            if rule == "renew" {
                assert_eq!(length, 42)
            }
        }
    }
    assert_eq!(replacements, 14);
}

fn construction(root: &Path) {
    let mut seen = BTreeSet::new();
    for name in ["letters", "faults", "prior"] {
        let file = load(root, name);
        let mut delivered = 0;
        for r in rows(&file) {
            near(
                n(&r, "prior") + n(&r, "cost"),
                n(&r, "out") + n(&r, "bound") + n(&r, "flying"),
            );
            assert_eq!(r["sign"] == r["read"], r["match"] == "1");
            if name == "letters" {
                let count = i(&r, "n");
                assert!((8..=39).contains(&count) && matches!(r["sign"], "+" | "-"));
                assert!(seen.insert((count, r["case"].to_owned(), r["sign"].to_owned())));
                let odd = count % 2 == 1;
                let works = match r["case"] {
                    "blind" => {
                        near(n(&r, "cost"), 4.015625);
                        assert_eq!(i(&r, "last"), count - 1 + i32::from(odd));
                        true
                    }
                    "together" => !odd,
                    "late" => odd,
                    _ => panic!("unknown timing"),
                };
                assert_eq!(r["delivered"] == "1", works);
            }
            if name == "prior" {
                assert_eq!((r["last"], r["read"]), ("-1", "?"));
            }
            if r["delivered"] == "1" {
                delivered += 1;
                assert_eq!((r["match"], r["sites"], n(&r, "leak")), ("1", "1", 0.));
                assert!(i(&r, "last") <= i(&r, "paid") && i(&r, "paid") < i(&r, "radiate"));
                assert!(i(&r, "paid") <= i(&r, "turned") && i(&r, "turned") <= i(&r, "decision"));
            }
        }
        assert_eq!(
            delivered,
            match name {
                "letters" => 128,
                "faults" => 120,
                _ => 0,
            }
        );
    }
    for r in rows(&load(root, "fresh")) {
        assert_eq!(r["word"], r["read"]);
        for (input, output) in [("reader_in", "reader_out"), ("writer_in", "writer_out")] {
            assert_eq!(r[input].split('/').count(), r[output].split('/').count());
        }
        assert_eq!(r["reader_out"].rsplit('/').next(), Some(r["word"]));
        assert!(i(&r, "last") < i(&r, "paid") && i(&r, "paid") < i(&r, "turned"));
    }
    for r in rows(&load(root, "relay")) {
        near(
            n(&r, "input"),
            n(&r, "output") + n(&r, "bound") + n(&r, "flying"),
        );
    }
    let mut selected = BTreeSet::new();
    let mut separated = 0;
    for name in ["handoff", "sever", "balance"] {
        for r in rows(&load(root, name)) {
            let mut total = n(&r, "pending") + n(&r, "dumped") + n(&r, "output2");
            for j in 0..3 {
                for key in ["bound", "flying", "removed"] {
                    total += n(&r, &format!("{key}{j}"));
                }
            }
            near(total, n(&r, "x").powi(2));
            let turned = ["turned0", "turned1", "turned2"].map(|k| i(&r, k));
            assert_eq!(turned.iter().all(|&t| t >= 0), r["complete"] == "1");
            let config = (
                r["x"].to_owned(),
                r["exposure"].to_owned(),
                r["h"].to_owned(),
            );
            if name == "handoff" {
                assert_eq!(n(&r, "flight_at_payment0") != 0., n(&r, "x") == 3.5);
                if r["slow"] == "1" && n(&r, "flight_at_payment0") == 0. {
                    assert!(selected.insert(config));
                    assert_eq!(
                        ["direction0", "direction1", "direction2"].map(|k| i(&r, k)),
                        [1, -1, 1]
                    );
                    assert!(turned[0] < turned[1] && turned[1] < turned[2]);
                    separated += i32::from(
                        (0..i(&r, "born1")).contains(&i(&r, "lost0"))
                            && (0..i(&r, "born2")).contains(&i(&r, "lost1")),
                    );
                }
            } else if name == "sever" {
                assert!(selected.contains(&config));
            }
        }
    }
    assert_eq!((selected.len(), separated), (111, 48));
    for r in rows(&load(root, "train_path")) {
        near(n(&r, "e"), energy(n(&r, "q"), n(&r, "p")));
        near(n(&r, "after"), energy(n(&r, "next_q"), n(&r, "next_p")));
        near(n(&r, "after") - n(&r, "e"), n(&r, "deposit"));
    }
}

fn energy(q: f64, p: f64) -> f64 {
    p * p + 0.5 * (1. - q.cos())
}

// Use a single periodic array, literal contact angles and a fixed iteration
// count. Integrate the average restoring force by Gauss quadrature instead
// of evaluating a sinc or iterating the production stopping criterion.
#[derive(Default, Clone, Copy)]
struct Point {
    q: f64,
    p: f64,
    a: f64,
    b: f64,
}
impl Point {
    fn advance(&mut self, sub: i32) -> [f64; 2] {
        let u = (self.a + self.b) / 2.;
        let w = (self.a - self.b) / 2.;
        let angle = (0.875 + 0.125 * self.q.cos()).acos() + 2. * (self.a * self.b / 4.).atan();
        let (s, c) = angle.sin_cos();
        let light = c * u - s * self.p;
        self.p = c * self.p + s * u;
        let step = 1. / f64::from(sub);
        for _ in 0..sub {
            let mut v = self.p;
            for _ in 0..if sub == 1 { 14 } else { 10 } {
                let mid = step * (v + self.p) / 4.;
                let average = [
                    (0.2386191860831969, 0.467913934572691),
                    (0.6612093864662645, 0.3607615730481386),
                    (0.932469514203152, 0.1713244923791704),
                ]
                .iter()
                .map(|(x, h)| h * (mid * x).cos())
                .sum::<f64>()
                    * (self.q + mid).sin();
                v = self.p - step * average / 4.;
            }
            self.q += step * (v + self.p) / 2.;
            self.p = v;
        }
        [light + w, light - w]
    }
    fn change(&mut self, kind: &str) -> f64 {
        match kind {
            "Erase" => {
                let e = energy(self.q, self.p);
                self.q = 0.;
                self.p = 0.;
                e
            }
            "Invert" => {
                self.q *= -1.;
                self.p *= -1.;
                0.
            }
            "Keep" => 0.,
            _ => panic!("unknown shift"),
        }
    }
}
fn replay(trace: &[Row]) {
    let mut state = [Point::default(); 24];
    state[0].q = FRAC_PI_2;
    state[0].p = -2.;
    let mut removed = [0.; 2];
    for (t, r) in trace.iter().enumerate() {
        assert_eq!(t as i32, i(r, "t"));
        near(state[0].a, n(r, "in_a"));
        near(state[0].b, n(r, "in_b"));
        let out = state.each_mut().map(|p| p.advance(4));
        if t == 22 {
            removed[1] = state[12].change(r["other"]);
        }
        if t == 23 {
            removed[0] = state[0].change(r["source"]);
        }
        for (j, pt) in state.iter_mut().enumerate() {
            pt.a = out[(j + 23) % 24][0];
            pt.b = out[(j + 1) % 24][1];
        }
        for (j, x, y, e) in [
            (0, "q", "p", "energy"),
            (12, "other_q", "other_p", "other_energy"),
        ] {
            let pt = state[j];
            near(pt.q, n(r, x));
            near(pt.p, n(r, y));
            near(energy(pt.q, pt.p), n(r, e));
        }
        near(out[0][0], n(r, "out_a"));
        near(out[0][1], n(r, "out_b"));
        near(removed[0], n(r, "source_cost"));
        near(removed[1], n(r, "other_cost"));
        let flying = state
            .iter()
            .map(|u| 0.5 * (u.a * u.a + u.b * u.b))
            .sum::<f64>();
        near(flying, n(r, "flying"));
        let total = flying + state.iter().map(|u| energy(u.q, u.p)).sum::<f64>();
        near(total, n(r, "total"));
        near(4.5, total + removed[0] + removed[1]);
    }
}

// Score every rate, resolution, erasure, inversion and beam collection.
// The crossing clock starts AFTER both interventions, at the end of 23.
fn rescore(r: &Row) {
    let mut state = [Point::default(); 24];
    state[0].q = FRAC_PI_2;
    state[0].p = -n(r, "x");
    let sub = i(r, "sub");
    let mut result = [-1; 3];
    let (mut base, mut start, mut peak, mut up, mut slots) = (0., 24, 0_f64, -1, 0);
    let mut collected = 0.;
    for t in 0..128 {
        let mut out = state.each_mut().map(|p| p.advance(sub));
        if t == 22 {
            near(state[12].change(r["other"]), n(r, "removed_b"));
        }
        if t == 23 {
            near(state[0].change(r["source"]), n(r, "removed_a"));
            base = state[0].q;
            near(base, n(r, "q23"));
        }
        let cut = match r["cut"] {
            "None" => false,
            "Early" => t < 27,
            "Late" => t >= 27,
            "All" => true,
            at => at.parse::<i32>().unwrap() == t,
        };
        if cut {
            collected += 0.5 * (out[12][0].powi(2) + out[12][1].powi(2));
            out[12] = [0.; 2];
        }
        for (j, pt) in state.iter_mut().enumerate() {
            pt.a = out[(j + 23) % 24][0];
            pt.b = out[(j + 1) % 24][1];
        }
        if t < 24 {
            continue;
        }
        let a = state[0];
        if energy(a.q, a.p) > 1. {
            slots += 1;
            if up < 0 {
                up = t;
            }
            if result[2] == -1 {
                peak = peak.max((a.q - base).abs() / TAU);
                if peak >= 1. && result[1] == -1 {
                    result = [start, t, -1];
                }
            }
        } else {
            if result[1] >= 0 && result[2] == -1 {
                result[2] = t;
            }
            base = a.q;
            start = t + 1;
        }
    }
    if result[1] < 0 && start < 128 {
        result[0] = start;
    }
    assert_eq!(result, ["entry", "turn", "end"].map(|k| i(r, k)), "{r:?}");
    assert_eq!((up, slots), (i(r, "first_up"), i(r, "slots")), "{r:?}");
    near(peak, n(r, "peak"));
    near(collected, n(r, "light"));
}

fn ring(root: &Path) {
    let file = load(root, "closed");
    let table = rows(&file);
    let mut counts = [0; 5];
    for r in &table {
        near(n(r, "remaining") + n(r, "dump"), n(r, "energy"));
        if matches!(r["mode"], "cut" | "blank") {
            assert_eq!(i(r, "turn"), -1);
        }
        if r["mode"] != "free" {
            continue;
        }
        let mirror = table
            .iter()
            .find(|s| {
                s["mode"] == "reverse" && ["x", "exposure", "length"].iter().all(|&k| r[k] == s[k])
            })
            .unwrap();
        for k in ["turn", "site", "end", "ties", "first_return", "code"] {
            assert_eq!(r[k], mirror[k]);
        }
        assert_eq!(i(r, "orientation"), -i(mirror, "orientation"));
        counts[0] += 1;
        counts[1] += i32::from(i(r, "turn") >= 0);
        counts[2] += i32::from(i(r, "code") >= 0);
        counts[3] += i32::from((0..i(r, "code")).contains(&i(r, "end")));
        counts[4] += i32::from((0..i(r, "turn")).contains(&i(r, "first_return")));
    }
    assert_eq!(counts, [204, 84, 83, 29, 25]);
    for r in rows(&load(root, "repeat")) {
        if r["mode"] == "long" && r["length"] == "25" && r["x"] == "3" && r["sub"] == "4" {
            assert_eq!((i(&r, "turn"), i(&r, "code")), (126, 136));
        }
    }
    for r in rows(&load(root, "intercept")) {
        near(n(&r, "outgoing") - n(&r, "incoming"), n(&r, "delta"));
        if i(&r, "arrival") >= 0 {
            assert!(i(&r, "arrival") >= i(&r, "at") + 12);
        }
        if i(&r, "coded") >= 0 {
            assert!(i(&r, "coded") >= i(&r, "arrival"));
        }
    }
    let file = load(root, "loop_path");
    let path = rows(&file);
    let file = load(root, "again");
    let experiments = rows(&file);
    let baseline: Vec<_> = experiments
        .iter()
        .filter(|r| r["source"] == "Keep" && r["other"] == "Keep")
        .collect();
    assert_eq!(baseline.len(), 18);
    assert_eq!(baseline.iter().filter(|r| i(r, "turn") >= 0).count(), 17);
    for r in &experiments {
        rescore(r);
        if (r["source"] == "Keep" && r["other"] == "Erase")
            || (r["source"] == "Erase" && r["other"] == "Keep")
        {
            assert_eq!(i(r, "turn"), -1);
        }
    }
    let file = load(root, "renewal");
    let traces = rows(&file);
    let free = &traces[..128];
    let mut forks = BTreeSet::new();
    for trace in traces.chunks_exact(128) {
        let id = (trace[0]["source"], trace[0]["other"]);
        assert!(forks.insert(id));
        assert!(trace.iter().all(|r| (r["source"], r["other"]) == id));
        replay(trace);
        let record = experiments
            .iter()
            .find(|r| r["sub"] == "4" && r["x"] == "2" && (r["source"], r["other"]) == id)
            .unwrap();
        for (key, k1, k2) in [
            ("first_in", "in_a", "in_b"),
            ("first_out", "out_a", "out_b"),
        ] {
            let first = trace
                .iter()
                .zip(free)
                .position(|(r, s)| [k1, k2].iter().any(|k| code(n(r, k)) != code(n(s, k))));
            assert_eq!(i(record, key), first.map_or(-1, |u| u as i32));
        }
        // Measure angular displacement only from the post-intervention state.
        let mut start = 23;
        let mut result = [-1; 3];
        for t in 24..128 {
            if n(&trace[t], "energy") <= 1. {
                if result[1] >= 0 {
                    result[2] = t as i32;
                    break;
                }
                start = t;
            } else if result[1] < 0 && (n(&trace[t], "q") - n(&trace[start], "q")).abs() >= TAU {
                result = [(start + 1) as i32, t as i32, -1];
            }
        }
        assert_eq!(result, ["entry", "turn", "end"].map(|k| i(record, k)));
        if id == ("Keep", "Keep") {
            assert_eq!(result, [37, 43, 48]);
        }
        if id == ("Keep", "Erase") {
            assert_eq!((result[1], i(record, "first_in")), (-1, 35));
        }
    }
    assert_eq!(forks.len(), 9);
    assert!(free[..24]
        .iter()
        .all(|r| n(r, "in_a") == 0. && n(r, "in_b") == 0.));
    assert!(n(&free[24], "in_a") != 0. && n(&free[24], "energy") < 1.);
    assert!(n(&free[35], "energy") < 1. && n(&free[35], "other_energy") < 1.);
    for (q, e, start, base, turn, end) in [
        ("q", "energy", 0, FRAC_PI_2, 4, 10),
        (
            "other_q",
            "other_energy",
            15,
            n(&free[14], "other_q"),
            22,
            27,
        ),
    ] {
        assert_eq!(free.iter().position(|r| n(r, e) > 1.), Some(start));
        assert_eq!(
            free[start..].iter().position(|r| n(r, e) <= 1.),
            Some(end - start)
        );
        assert_eq!(
            free[start..end]
                .iter()
                .position(|r| (n(r, q) - base).abs() >= TAU),
            Some(turn - start)
        );
    }
    for row in path.iter().filter(|r| r["x"] == "2" && r["mode"] == "free") {
        let r = &free[i(row, "t") as usize];
        near(n(row, "source"), n(r, "energy"));
        near(n(row, "other"), n(r, "other_energy"));
        near(n(row, "flight"), n(r, "flying"));
    }
    for r in rows(&load(root, "rays")) {
        rescore(&r);
        assert_eq!(
            i(&r, "turn") == -1,
            matches!(r["cut"], "Early" | "Late" | "All")
        );
        if r["cut"].parse::<i32>().is_ok_and(|v| v >= 32) {
            assert_eq!(i(&r, "turn"), 43);
        }
    }
}

fn followup(root: &Path) {
    let g = load(root, "inverse");
    let grid = rows(&g);
    let file = load(root, "challenge");
    let trials = rows(&file);
    let mut keyset = BTreeSet::new();
    for r in &trials {
        assert!(keyset.insert((r["site"], r["exposure"], r["gain"], r["dose"])));
        let base = grid
            .iter()
            .find(|s| ["gain", "site", "exposure"].iter().all(|&k| s[k] == r[k]))
            .unwrap();
        near(n(r, "cost"), 0.5 * n(r, "dose").powi(2));
        assert_eq!(i(base, "pairs"), i(r, "pairs"));
        let same = [
            "same0", "same1", "same4", "same8", "same16", "same32", "same64",
        ]
        .map(|k| i(r, k));
        assert_eq!(same[0], i(r, "pairs"));
        assert!(same.windows(2).all(|x| x[1] <= x[0]));
        assert_eq!(same[5], 0);
        assert_eq!(same[6], 0);
        assert!(i(r, "earlier") + i(r, "later") <= i(r, "pairs"));
        assert!(i(r, "created") <= i(r, "below") && i(r, "below") <= i(r, "remnant"));
        assert!(i(r, "lost") <= i(r, "active"));
        if n(r, "dose") == 0. {
            assert_eq!(same[4] + i(r, "created") + i(r, "lost"), 0);
        }
    }
    let sum = |dose: f64, k: &str| {
        trials
            .iter()
            .filter(|r| n(r, "dose") == dose && i(r, "gain") == 16)
            .map(|r| i(r, k))
            .sum::<i32>()
    };
    assert_eq!(
        ["pairs", "same1", "same4", "same8", "same16"].map(|k| sum(0., k)),
        [9501, 1630, 42, 16, 0]
    );
    assert_eq!(
        ["earlier", "later", "created", "lost", "active", "remnant"].map(|k| sum(-8., k)),
        [1536, 240, 127, 19, 328, 260]
    );
    let mut windows = [0; 3];
    let mut longest = 0;
    for r in rows(&load(root, "exchange")) {
        let arrival = i(&r, "first") + 2 * i(&r, "site") - 1;
        assert_eq!(i(&r, "arrival"), arrival);
        let split = i(&r, "first") + i(&r, "ask");
        longest = longest.max(split);
        assert!(n(&r, "energy_a") > 1. && n(&r, "energy_b") < 1.);
        assert_eq!((i(&r, "sign_a"), i(&r, "sign_b")), (1, -1));
        let group = match split.cmp(&arrival) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => {
                assert_eq!((i(&r, "near_a"), i(&r, "near_b")), (0, 0));
                2
            }
        };
        windows[group] += 1;
        assert_eq!(i(&r, "blind"), 0);
    }
    assert_eq!((windows, longest), ([10, 103, 8], 4));
    let mut robust = 0;
    for r in rows(&load(root, "signs")) {
        assert_eq!(
            (r["matched"], r["a_class"], r["b_class"]),
            ("1", "Active", "Remnant")
        );
        let exchanged = i(&r, "turn_aw") >= 0
            && i(&r, "turn_bw") == -1
            && i(&r, "turn_a") == -1
            && i(&r, "turn_b") >= 0;
        assert_eq!(exchanged, i(&r, "swap") == 1);
        assert_eq!(exchanged, (-8.08..=-7.92).contains(&n(&r, "dose")));
        if exchanged {
            robust += 1;
            assert_eq!(i(&r, "ask"), 4);
            assert!(
                n(&r, "asked_a") < n(&r, "listened_a") && n(&r, "asked_b") > n(&r, "listened_b")
            );
        }
        for (raw, mark) in [("raw_a", "code_a"), ("raw_b", "code_b")] {
            let codes = r[raw]
                .split('|')
                .map(|v| (v.parse::<f64>().unwrap() * 16.).round() as i32)
                .collect::<Vec<_>>();
            assert_eq!(
                codes,
                r[mark]
                    .split('|')
                    .map(|v| v.parse::<i32>().unwrap())
                    .collect::<Vec<_>>()
            );
        }
    }
    assert_eq!(robust, 18);
    for name in ["voices", "silence"] {
        let file = load(root, name);
        let table = rows(&file);
        let mut wires = vec![];
        for trace in table.chunks_exact(65) {
            let mut spent = n(&trace[0], "initial");
            let mut out = 0.;
            let mut base = n(&trace[0], "q");
            let mut turn = -1;
            let mut wire = vec![];
            for (t, r) in trace.iter().enumerate() {
                let beam = match t {
                    0 => -0.5,
                    1 if r["mode"] == "ask" => n(r, "dose"),
                    _ => 0.,
                };
                assert_eq!(
                    (i(r, "t"), i(r, "first"), n(r, "sent_a"), n(r, "sent_b")),
                    (t as i32, 0, beam, 0.)
                );
                spent += beam * beam / 2.;
                out += (n(r, "got_a").powi(2) + n(r, "got_b").powi(2)) / 2.;
                near(out, n(r, "received"));
                near(spent, out + n(r, "total"));
                near(energy(n(r, "q"), n(r, "p")), n(r, "energy"));
                let mark = ["sa", "sb", "ra", "rb"].map(|k| i(r, k));
                assert_eq!(
                    mark,
                    ["sent_a", "sent_b", "got_a", "got_b"]
                        .map(|k| (n(r, k) * n(r, "gain")).round() as i32)
                );
                wire.push(mark);
                if n(r, "energy") <= 1. {
                    base = n(r, "q");
                } else if turn < 0 && (n(r, "q") - base).abs() >= TAU {
                    turn = t as i32;
                }
            }
            assert!(trace.iter().all(|r| i(r, "turn") == turn));
            wires.push(wire);
        }
        if name == "silence" {
            for (j, count) in [(0, 2), (1, 4)] {
                assert_eq!(
                    wires[j].iter().zip(&wires[j + 2]).position(|(a, b)| a != b),
                    Some(count)
                );
            }
            assert_eq!(
                wires[1][..4],
                [[-8, 0, -1, 0], [-128, 0, 0, 0], [0, 0, 1, 0], [0, 0, 1, 0]]
            );
            assert_eq!(
                [0, 65, 130, 195].map(|j| i(&table[j], "turn")),
                [11, -1, -1, 14]
            );
        }
    }
    let file = load(root, "census");
    let results = rows(&file);
    for pair in results.chunks_exact(2) {
        assert_eq!(pair[0]["label"], "history");
        assert_eq!(pair[1]["label"], "answer");
        assert_eq!(i(&pair[1], "records"), i(&pair[0], "records"));
        assert_eq!(
            ["a", "b", "other"].map(|k| i(&pair[0], k)),
            [14550, 2196, 34033]
        );
        for r in pair {
            assert_eq!(i(r, "a") + i(r, "b") + i(r, "other"), 50779);
            assert_eq!(
                ["right", "wrong", "unseen", "unclear"]
                    .map(|k| i(r, k))
                    .iter()
                    .sum::<i32>(),
                25272
            );
            if i(r, "samples") == 33 {
                assert_eq!(i(r, "ambiguous"), 0);
                assert_eq!(
                    i(r, "unseen"),
                    if i(r, "gain") == 16 { 23062 } else { 25272 }
                );
                assert_eq!(i(r, "wrong"), 0);
            }
        }
    }
}

fn surface(root: &Path) {
    let file = load(root, "surface");
    let frames = rows(&file);
    let file = load(root, "renewal");
    let free = rows(&file);
    for (t, ring) in frames.chunks_exact(24).enumerate() {
        let mut book = 0.;
        for (j, r) in ring.iter().enumerate() {
            assert_eq!((i(r, "t"), i(r, "site")), (t as i32, j as i32));
            let previous = |x: usize, key: &str| {
                if t == 0 {
                    0.
                } else {
                    n(&frames[24 * (t - 1) + x], key)
                }
            };
            near(n(r, "in_a"), previous((j + 23) % 24, "out_a"));
            near(n(r, "in_b"), previous((j + 1) % 24, "out_b"));
            let old = if t == 0 && j == 0 {
                4.5
            } else {
                previous(j, "energy")
            };
            let e = energy(n(r, "q"), n(r, "p"));
            near(e, n(r, "energy"));
            near(e - old, n(r, "deposit"));
            let outgoing = (n(r, "out_a").powi(2) + n(r, "out_b").powi(2)) / 2.;
            near(
                outgoing + n(r, "deposit"),
                (n(r, "in_a").powi(2) + n(r, "in_b").powi(2)) / 2.,
            );
            book += e + outgoing;
        }
        near(book, 4.5);
        for k in ["q", "p", "energy", "in_a", "in_b", "out_a", "out_b"] {
            near(n(&ring[0], k), n(&free[t], k));
        }
        near(n(&ring[12], "energy"), n(&free[t], "other_energy"));
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("knock", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            for &(name, _) in FILES {
                assert!(
                    load(Path::new(p), name) == load(Path::new("docs/knock"), name),
                    "changed bytes in {name}"
                );
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Checking selected relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/knock"), name);
                assert_eq!(text.lines().next(), saved.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_knock [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    for &(name, _) in FILES {
        for r in rows(&load(root, name)) {
            for key in ["residual", "error", "fork_error", "drift"] {
                if r.contains_key(key) {
                    assert!(n(&r, key).abs() < 2e-9, "{name} {key}")
                }
            }
        }
    }
    light(root);
    histories(root);
    decisions(root);
    construction(root);
    followup(root);
    surface(root);
    ring(root);
    println!(
        "Verified optical records, interventions, decisions and 202 independent periodic replays"
    );
    ExitCode::SUCCESS
}
