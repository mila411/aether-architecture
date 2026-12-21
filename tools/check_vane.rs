#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("choices", 336),
    ("lean", 4680),
    ("triangles", 180),
    ("legacy", 592),
    ("drift", 330),
    ("orders", 1764),
    ("alone", 864),
    ("range", 1030),
    ("wear", 10240),
    ("orbit", 1760),
    ("basins", 1144),
    ("paired", 576),
    ("allocation", 900),
    ("margin", 1206),
    ("saturation", 462),
    ("darkness", 528),
    ("processes", 72),
];

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(_: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if matches!(k, "case" | "control" | "mount" | "seed" | "termination") {
        return Ok(0.);
    }
    if let Ok(n) = y.parse::<f64>() {
        if !n.is_finite() {
            return Err("non-finite");
        }
        if k == "error" && !(0.0..1e-12).contains(&n) {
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
    let value = r[k].parse::<f64>().unwrap();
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

fn account(root: &Path) {
    for &(name, _) in FILES {
        for r in table(&load(root, name)) {
            for k in [
                "mirror_errors",
                "eye_errors",
                "matched_input_errors",
                "unequal",
            ] {
                if r.contains_key(k) {
                    assert_eq!(i(&r, k), 0);
                }
            }
            if matches!(name, "lean" | "basins") {
                continue;
            }
            let dose = if name == "darkness" {
                4096.
            } else {
                n(&r, "dose")
            };
            let stored = n(
                &r,
                if name == "triangles" {
                    "residue"
                } else {
                    "stored"
                },
            );
            let spent = if r.contains_key("spent") {
                n(&r, "spent")
            } else {
                n(&r, "escaped")
                    + n(&r, "heat")
                    + if r.contains_key("dump") {
                        n(&r, "dump")
                    } else {
                        0.
                    }
            };
            assert!(
                (dose - spent - stored).abs() < 1e-9 && stored >= 0. && spent >= 0.,
                "ledger {name}"
            );
        }
    }
}

// No ray, delay line or time-step loop. In a free body hit one mouth
// at a time. Jump between impulses by summing the intervening decay.
#[derive(Default)]
struct Geometry {
    q: [f64; 3],
    p: [f64; 3],
}
impl Geometry {
    fn pulse(&mut self, g: f64, j: usize, amplitude: f64, interval: usize) {
        let w = self.q.map(|v| (2. * g * v).exp());
        let s = w.iter().sum::<f64>();
        let r = 0.75f64.powi(interval as i32);
        for k in 0..3 {
            // j=0 denotes two simultaneous H inputs at the side mouths.
            let proportion = if j == 0 {
                (2. * w[k].sqrt() * (w[1].sqrt() + w[2].sqrt()) / s - f64::from(k != 0)).powi(2)
            } else if j == k {
                (2. * w[j] / s - 1.).powi(2)
            } else {
                4. * w[j] * w[k] / s / s
            };
            let power = amplitude * amplitude * proportion;
            let p = self.p[k];
            let kick = p + power * (1. / 128. - p / 32768.) / (1. + power / 65536.);
            self.q[k] += 4. * (1. - r) * kick;
            self.p[k] = r * kick;
        }
    }
}

fn geometry(root: &Path) {
    for name in ["alone", "range"] {
        for r in table(&load(root, name)) {
            let single = name == "alone";
            let mut b = Geometry::default();
            let mut q = 0.;
            for j in 0..2 {
                let key = |a, b, c| {
                    if single {
                        a
                    } else if j == 0 {
                        b
                    } else {
                        c
                    }
                };
                let lag = i(&r, key("lag", "lag1", "lag2"));
                let amp = n(&r, key("amplitude", "a1", "a2"));
                let rest = i(&r, key("rest", "rest1", "rest2"));
                let g = n(&r, "gain");
                let first = if single {
                    r[["first", "second"][j]] == "1"
                } else {
                    j == 0 || r["relation"] == "1"
                };
                if lag == 0 {
                    b.pulse(g, 0, amp, rest + 1);
                } else {
                    b.pulse(g, if first { 1 } else { 2 }, amp, lag);
                    b.pulse(g, if first { 2 } else { 1 }, amp, rest + 1);
                }
                if j == 0 {
                    q = b.q[0];
                    close(q, n(&r, "q1"));
                } else {
                    close(b.q[0] - q, n(&r, if single { "travel" } else { "motion" }));
                }
                if single {
                    close(b.q[1] - b.q[2], n(&r, ["gap1", "gap2"][j]));
                }
            }
        }
    }

    for r in table(&load(root, "lean")) {
        let d = 2. * n(&r, "gain") * (n(&r, "qc") - n(&r, "qb"));
        close(1. / (1. + d.exp()), n(&r, "share_b"));
    }
    for r in table(&load(root, "triangles")) {
        if r["amplitude"] == "0" && r["ab"] == r["ac"] {
            assert_eq!(n(&r, "peak_gap"), 0.);
        }
    }
    let d = load(root, "choices");
    let choices = table(&d);
    let q = one(&choices, |r| {
        r["gain"] == "1" && r["amplitude"] == "0.0001" && r["seed"] == "single"
    });
    assert_eq!(i(q, "first90"), 1194);
    assert!(n(q, "next_b") < 1e-30);
}

fn readings(root: &Path) {
    let f = load(root, "legacy");
    let rs = table(&f);
    for r in &rs {
        close(
            n(r, "energy4"),
            n(r, "real4").powi(2) + n(r, "imag4").powi(2),
        );
        close(n(r, "final_eye") - n(r, "eye"), n(r, "travel"));
    }
    let pick = |order: &str, past: &str| {
        one(&rs, |r| {
            r["gain"] == "1"
                && r["order"] == order
                && r["past"] == past
                && r["pump"] == "640"
                && r["drain"] == "1"
        })
    };
    for (a, b) in [("1", "-1"), ("-1", "1"), ("0", "0")] {
        let left = pick(a, "1");
        let right = pick(b, "-1");
        close(n(left, "b") - n(left, "c"), std::f64::consts::PI);
        close(n(right, "c") - n(right, "b"), std::f64::consts::PI);
        for k in ["eye", "real4", "imag4", "p4", "observed", "travel"] {
            assert_eq!(left[k], right[k]);
        }
    }
    close(n(pick("1", "1"), "energy4"), 0.48502440776849);
    close(n(pick("1", "-1"), "energy4"), 0.30142578888609);

    let d = load(root, "drift");
    let rows = table(&d);
    for r in rows.iter().filter(|r| r["probe"] == "0") {
        assert_eq!(n(r, "observed"), 0.);
        assert_eq!(n(r, "travel"), 0.);
    }
    let contrast = |k: &str, age: &str| {
        let pick = |s: &str| {
            one(&rows, |r| {
                r["probe"] == "1" && r["order"] == "1" && r["past"] == s && r["dwell"] == age
            })
        };
        n(pick("1"), k) - n(pick("-1"), k)
    };
    assert!(contrast("energy4", "512") > 0.18 && contrast("energy4", "544") < 0.);
    assert!(contrast("p4", "512") > 0. && contrast("p4", "576") < 0.);
    let f = load(root, "range");
    let rs = table(&f);
    for (case, n_cases, a, b) in [
        ("phase", 128, 128, 128),
        ("timing", 128, 128, 128),
        ("near", 128, 117, 119),
        ("broad", 128, 61, 40),
        ("nominal", 1, 1, 1),
        ("one_even", 1, 0, 0),
        ("two_even", 1, 0, 0),
    ] {
        let mut write = 0;
        let mut read = 0;
        for s in 1..=n_cases {
            let pick = |order: &str| {
                one(&rs, |r| {
                    r["case"] == case && i(r, "sample") == s && r["relation"] == order
                })
            };
            let p = pick("1");
            let q = pick("-1");
            for k in ["gain", "lag1", "lag2", "rest1", "rest2", "dose2", "q1"] {
                assert_eq!(p[k], q[k]);
            }
            write += usize::from(
                n(p, "during") * 2. < n(p, "dose2") && n(q, "during") * 2. > n(q, "dose2"),
            );
            read += usize::from(n(p, "home") < n(p, "sides") && n(q, "home") > n(q, "sides"));
        }
        assert_eq!((write, read), (a, b));
    }
    let f = load(root, "orders");
    let rs = table(&f);
    for pair in rs.chunks_exact(14) {
        for (a, b) in [(0, 6), (7, 13), (4, 11)] {
            for k in ["travel", "out2", "later"] {
                assert_eq!(pair[a][k], pair[b][k]);
            }
        }
    }
    let f = load(root, "paired");
    let rs = table(&f);
    let mut total = 0;
    for pair in rs.chunks_exact(2) {
        let r = &pair[0];
        if r["gain"] == "-1" && r["lag"] == "8" && r["amplitude"] == "8" {
            assert!(n(r, "remote") < 64. && n(&pair[1], "remote") > 64.);
            assert!(n(r, "far_travel") < n(&pair[1], "far_travel"));
            total += 1;
        }
    }
    assert_eq!(total, 12);
}

fn repeated(root: &Path) {
    let f = load(root, "orbit");
    let rs = table(&f);
    for r in &rs {
        let [a, b, c] = ["qa", "qb", "qc"].map(|k| (-2. * n(r, k)).exp());
        let x = a / (a + b + c);
        close(n(r, "x"), x);
        close(n(r, "scatter"), (2. * x - 1.).powi(2));
        assert!(n(r, "law_error") < 1e-11);
        if r["control"] == "mirror" {
            assert_eq!(n(r, "field_error"), 0.);
        }
    }
    let pick = |c: &str, j: usize| {
        one(&rs, |r| {
            r["control"] == c && r["relation"] == "1" && i(r, "read") == j
        })
    };
    close(n(pick("matched", 1), "x"), n(pick("rest", 1), "x"));
    assert!(n(pick("matched", 1), "field_error") < 1e-14);
    assert!(n(pick("matched", 2), "field_error") > 1e-3);
    assert!(n(pick("matched", 51), "home") < 0.5 && n(pick("matched", 52), "home") > 0.5);
    assert!((n(pick("rest", 512), "x") - (3. + 3f64.sqrt()) / 6.).abs() < 1e-6);
    assert!(n(pick("matched", 512), "x") < 1e-12);
    for r in table(&load(root, "basins")) {
        if n(&r, "gap") == 0. {
            let x = n(&r, "x0");
            let threshold = (3. - 3f64.sqrt()) / 6.;
            close(
                n(&r, "x2048"),
                if x < threshold { 0. } else { 1. - threshold },
            );
        }
    }
    let f = load(root, "wear");
    let rs = table(&f);
    for r in rs
        .iter()
        .filter(|r| r["period"] == "64" && r["amplitude"] == "1")
    {
        assert_eq!(n(r, "home") > n(r, "sides"), r["relation"] == "-1");
    }
    for r in table(&load(root, "darkness")) {
        close(
            n(&r, "links") + n(&r, "bound") + n(&r, "kinetic"),
            n(&r, "stored"),
        );
        assert_eq!(n(&r, "gap"), 0.);
    }
    for r in table(&load(root, "saturation")) {
        if r["read"] == "1" && r["relation"] == "-1" && matches!(r["width"], "3" | "4") {
            assert_eq!(n(&r, "home") > n(&r, "sides"), r["width"] == "4");
        }
    }
}

fn service(root: &Path) {
    let mut counts = [0; 3];
    for name in ["allocation", "margin"] {
        for r in table(&load(root, name)) {
            let actions = i(&r, "b") + i(&r, "c");
            if r["lag"] == "0" {
                assert_eq!(i(&r, "b"), i(&r, "c"));
            }
            if name == "allocation" && n(&r, "offer") > 0. {
                counts[actions.min(2)] += 1;
                if actions == 1 {
                    assert!(i(&r, "prep_b") + i(&r, "prep_c") > 0);
                }
            }
            if name == "margin" && r["gain"] == "1" && r["amplitude"] == "1" && r["lag"] == "2" {
                assert_eq!(actions == 1, (3.567..=3.584).contains(&n(&r, "offer")));
            }
        }
    }
    assert_eq!(counts, [458, 8, 344]);
    let f = load(root, "processes");
    let rs = table(&f);
    let mut checks = 0;
    for worlds in rs.chunks_exact(3) {
        let (p, x, y) = (&worlds[0], &worlds[1], &worlds[2]);
        assert_eq!(
            [p["termination"], x["termination"], y["termination"]],
            ["open", "exit", "sealed"]
        );
        for k in ["swap", "retry", "fresh", "worker", "cut"] {
            assert_eq!(p[k], x[k]);
            assert_eq!(p[k], y[k]);
        }
        assert_eq!(i(p, "cut"), 133);
        assert_eq!(i(p, "worker"), 2 - i(p, "swap"));
        for k in [
            "client",
            "retry_b",
            "retry_c",
            "fresh_b",
            "fresh_c",
            "late_b",
            "late_c",
            "comparisons",
        ] {
            assert_eq!(x[k], y[k]);
        }
        assert_eq!(i(x, "initial_b") + i(x, "initial_c"), 0);
        assert_eq!(i(y, "initial_b") + i(y, "initial_c"), 1);
        assert_eq!(i(x, "comparisons"), 451);
        checks += i(x, "comparisons");
        let retry = i(x, "retry_b") + i(x, "retry_c");
        if x["retry"] == "4" {
            assert_eq!(retry, 1);
        }
        if x["retry"] == "3.575" {
            assert_eq!(retry, 0);
        }
        if x["fresh"] == "4" {
            assert_eq!(
                i(x, "fresh_b") + i(x, "fresh_c"),
                usize::from(x["retry"] == "0")
            );
        }
    }
    assert_eq!(checks, 10824);
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("vane", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/vane"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_vane [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    account(root);
    geometry(root);
    readings(root);
    repeated(root);
    service(root);
    println!("Checked energy, impulse geometry, exchange, queries and worker records");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_zero_and_small_residuals() {
        assert!(strict("orbit", "dx", "0", "-0").is_err());
        assert!(strict("paired", "largest", "0", "1e-16").is_err());
        assert!(strict("processes", "error", "0.1", "0.1").is_err());
        assert!(strict("range", "q1", "NaN", "NaN").is_err());
        assert!(compare_tables::table(strict, "range", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err());
    }
}
