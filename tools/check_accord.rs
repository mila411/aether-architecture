#![forbid(unsafe_code)]
//! Reconstruct selected measurements without linking the simulator.
//! The default is strict. --relations never certifies byte reproduction.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};

const FILES: &[(&str, usize)] = &[
    ("trace", 1168),
    ("blocks", 1680),
    ("domain", 1890),
    ("probes", 1680),
    ("aliases", 8),
    ("shocks", 3072),
    ("reservoir", 756),
    ("balance", 1600),
    ("readback", 640),
    ("cadence", 1536),
    ("twins", 2304),
    ("aperture", 720),
    ("asking", 336),
    ("marking", 5040),
    ("reversal", 1440),
    ("occupation", 396),
    ("antipodes", 264),
    ("failures", 1560),
    ("returns", 9216),
    ("traffic", 4320),
    ("repair", 1728),
    ("boundary", 144),
    ("orientation", 110),
    ("transit", 84),
    ("processes", 55),
];

type Row<'a> = BTreeMap<&'a str, &'a str>;

fn strict(_: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if x != y {
        return Err("different archived field");
    }
    if let Ok(n) = y.parse::<f64>() {
        if !n.is_finite() {
            return Err("non-finite");
        }
        if k == "error" && !(0.0..2e-13).contains(&n) {
            return Err("energy drift");
        }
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
fn total(q: &[Row], k: &str) -> f64 {
    q.iter().map(|r| n(r, k)).sum()
}

fn fraction(r: &Row, m: &str, a: &str, b: &str) {
    let sum = n(r, a) + n(r, b);
    if sum == 0. {
        assert_eq!(r["fraction"], "");
    } else {
        close(n(r, m) / sum, n(r, "fraction"));
    }
}

fn motion(root: &Path) {
    // The first record uses only real H inputs. Recover signed cavity
    // amplitudes rather than taking a square root of the archived output.
    let text = load(root, "trace");
    let trace = table(&text);
    let mut h = [0.; 2];
    let mut old = [0.; 2];
    let mut p = [0.; 2];
    let mut e = 0.;
    for (j, r) in trace.iter().enumerate() {
        assert_eq!(i(r, "contact"), j + 1);
        let mut out = [0.; 2];
        let mut heat = 0.;
        let mut dump = 0.;
        let turn = |p: f64, x: f64, g: f64| (p * (1. - x * g * g) + 2. * g * x) / (1. + x * g * g);
        for k in 0..2 {
            let idx = k + 1;
            let field = |name: &str| n(r, &format!("{name}{idx}"));
            let a = field("arrive");
            close(
                a,
                if j < 2 {
                    0.
                } else {
                    n(&trace[j - 2], &format!("side{idx}"))
                },
            );
            let w = turn(p[k], a, 1. / 64.);
            dump += p[k] * p[k] + a - w * w;
            let x = if k == 0 {
                n(r, "first")
            } else {
                n(r, "second")
            };
            let w2 = turn(w, x, 1. / 256.);
            let incoming = x.sqrt() * (1. - x / 65536. - w / 128.) / (1. + x / 65536.);
            let t = 0.25 + 0.125 * (0.5f64 * old[k]).cos();
            let (c, s) = ((1. - t).sqrt(), t.sqrt());
            out[k] = (c * incoming + s * h[k]) / 2f64.sqrt();
            h[k] = c * h[k] - s * incoming;
            close(h[k] * h[k], field("h"));
            close(old[k] + w2, field("q"));
            p[k] = w2 * 0.75;
            close(p[k], field("p"));
            heat += w2 * w2 - p[k] * p[k];
        }
        let (u, v) = (out[0], out[1]);
        close(n(r, "u"), u * u);
        close(n(r, "v"), v * v);
        let base = (u * u + v * v) * 0.5;
        let gap = old[0] - old[1];
        close(n(r, "plus"), base + u * v * gap.cos());
        close(n(r, "minus"), base - u * v * gap.cos());
        close(n(r, "side1"), base - u * v * gap.sin());
        close(n(r, "side2"), base + u * v * gap.sin());
        close(n(r, "heat"), heat);
        close(n(r, "dump"), dump);
        e += n(r, "first") + n(r, "second") - heat - dump - u * u - v * v;
        close(e, n(r, "retained"));
        old = [n(r, "q1"), n(r, "q2")];
    }
    let text = load(root, "blocks");
    for r in table(&text) {
        let e = n(&r, "u") + n(&r, "v");
        close(e, n(&r, "plus") + n(&r, "minus"));
        fraction(&r, "minus", "u", "v");
        let ok = n(&r, "u").min(n(&r, "v")) >= 6.4
            && n(&r, "d1").abs().min(n(&r, "d2").abs()) > 0.05
            && n(&r, "minus") < 1e-5 * e;
        assert_eq!(i(&r, "moving"), ok as usize);
        if r["wire"] == "cross" && r["drive"] == "tone" && r["past1"] == "48" && r["past2"] == "16"
        {
            let end = 144 + 64 * i(&r, "block");
            for k in ["u", "v", "plus", "minus"] {
                close(n(&r, k), total(&trace[end - 64..end], k));
            }
        }
    }
}

fn forks(root: &Path) {
    for r in table(&load(root, "transit")) {
        let a = i(&r, "first_cells") + 1;
        let b = i(&r, "second_cells") + 1;
        assert_eq!((i(&r, "arrival1"), i(&r, "arrival2")), (a, b));
        if a != b {
            assert_eq!(i(&r, "first_residual"), a.min(b));
        }
        close(
            n(&r, "vminus") / (n(&r, "v1") + n(&r, "v2")),
            n(&r, "pulse_fraction"),
        );
        close(n(&r, "input"), n(&r, "stored") + n(&r, "exit"));
    }
    for name in ["probes", "readback"] {
        for r in table(&load(root, name)) {
            fraction(&r, "dminus", "du", "dv");
        }
    }
    for r in table(&load(root, "domain")) {
        fraction(&r, "minus", "u", "v");
        if i(&r, "last_four") == 1 {
            assert!(i(&r, "matched_blocks") >= 4 && n(&r, "final_fraction") < 1e-5);
        }
    }
    for r in table(&load(root, "aliases")) {
        close(n(&r, "q1"), std::f64::consts::TAU * n(&r, "turns"));
        close(n(&r, "k1"), 0.25 + 0.125 * (n(&r, "q1") * 0.5).cos());
        assert!(n(&r, "rest_energy") < 1e-30);
    }
    for r in table(&load(root, "shocks")) {
        close(n(&r, "minus") / n(&r, "energy"), n(&r, "fraction"));
        assert_eq!(n(&r, "pump") > 0., r["mode"] == "replay");
    }
    for r in table(&load(root, "reservoir")) {
        close(n(&r, "input"), n(&r, "exit") + n(&r, "retained"));
        let ok = n(&r, "first_probe") > 1e-3
            && n(&r, "last_probe") < 1e-5
            && n(&r, "late_light") >= 12.8;
        assert_eq!(i(&r, "recovered"), ok as usize);
    }
    for r in table(&load(root, "balance")) {
        if r["mode"] == "equal" {
            assert_eq!(r["side1"], r["side2"]);
        }
        if r["mode"] != "cut" {
            close(n(&r, "side1") + n(&r, "side2"), n(&r, "total"));
        }
    }
    for r in table(&load(root, "cadence")) {
        fraction(&r, "minus", "first", "second");
        close(
            n(&r, "plus") + n(&r, "minus"),
            n(&r, "first") + n(&r, "second"),
        );
        assert_eq!(i(&r, "first_count"), 64 * i(&r, "block"));
    }
}

const TOLL: f64 = 1. / 131072.;
fn eyes(root: &Path) {
    let raw = load(root, "twins");
    let data = load(root, "aperture");
    let summary = table(&data);
    for q in table(&raw).chunks_exact(384) {
        let s = one(&summary, |s| {
            s["layout"] == q[0]["layout"]
                && s["probe"] == q[0]["probe"]
                && s["control"] == "both"
                && s["dose"] == "12"
                && s["peer_scale"] == "1"
        });
        let mut changed = 0;
        for (j, r) in q.iter().enumerate() {
            assert_eq!(i(r, "contact"), j + 1);
            let vector = |k: char| ['x', 'y', 'z', 'w'].map(|c| n(r, &format!("{k}{c}")));
            let norm = |v: [f64; 4]| v.iter().map(|x| x * x).sum::<f64>();
            let distance = |a: [f64; 4], b: [f64; 4]| norm(std::array::from_fn(|i| a[i] - b[i]));
            let (x, y, u, v) = (vector('d'), vector('n'), vector('s'), vector('t'));
            for (l, t, p, z, m, a) in [
                (x, u, "load_d", "ref_d", "mouth_d", "action_d"),
                (y, v, "load_n", "ref_n", "mouth_n", "action_n"),
            ] {
                close(n(r, p), norm(l) / 2.);
                close(n(r, m) + n(r, z), norm(l) + norm(t));
                assert_eq!(i(r, a), (n(r, p) >= TOLL) as usize);
            }
            close(n(r, "diff_gap"), distance(x, y));
            close(n(r, "sum_gap"), distance(u, v));
            changed += (x != y) as usize;
            if s["layout"] == "paired" && s["probe"] == "0" {
                assert_eq!(x, y);
                assert_eq!(u, v.map(|z| -z));
                assert_eq!(r["motion_equal"], "1");
            }
        }
        assert_eq!(changed, i(s, "unequal"));
        for (name, k) in [
            ("difference_energy", "diff_gap"),
            ("sum_gap", "sum_gap"),
            ("d_actions", "action_d"),
            ("n_actions", "action_n"),
        ] {
            close(n(s, name), total(q, k));
        }
    }
    for r in table(&load(root, "asking")) {
        if r["connected"] == "0" || r["first_report"].is_empty() {
            assert_eq!(r["unequal"], "0");
        } else {
            assert_eq!(
                i(&r, "first_difference"),
                i(&r, "first_report") + i(&r, "link") + 13
            );
        }
    }
    for r in table(&load(root, "boundary")) {
        if r["offset"] == "0" {
            if r["active"] == "0" || r["first_report"].is_empty() {
                assert_eq!(r["local_changes"], "0");
            } else {
                assert_eq!(
                    i(&r, "first_inlet"),
                    i(&r, "first_report") + i(&r, "long") + 3
                );
            }
        } else {
            assert_eq!(i(&r, "first_inlet"), i(&r, "long") + 1);
        }
    }
}

fn register(root: &Path) {
    let raw = load(root, "marking");
    let data = load(root, "reversal");
    let rows = table(&data);
    for q in table(&raw).chunks_exact(1680) {
        let mut energy = 0.;
        let mut old = 0.;
        for r in q {
            close(n(r, "passed"), (n(r, "minus") - 0.25).max(0.));
            close(n(r, "plus") + n(r, "minus"), n(r, "first") + n(r, "second"));
            close(n(r, "mark") - old, n(r, "velocity") / 0.75);
            old = n(r, "mark");
            energy += n(r, "drive1") + n(r, "drive2") - n(r, "exit");
            close(energy, n(r, "storage"));
        }
        let kind = q[0]["kind"];
        let r = one(&rows, |r| {
            r["wire"] == "cross"
                && r["flight"] == "2"
                && r["floor"] == "0.25"
                && r["amplitude"] == "1"
                && r["old"] == "0"
                && r["kind"] == kind
        });
        for (k, start, len) in [
            ("first", 656, 32),
            ("return", 1168, 32),
            ("pre_tail", 528, 128),
            ("post_tail", 1040, 128),
        ] {
            close(n(r, k), total(&q[start..start + len], "passed"));
        }
    }
    for r in rows {
        close(n(&r, "input"), n(&r, "stored") + n(&r, "exit"));
        let pre = n(&r, "pre_tail") == 0. && n(&r, "pre_lit") >= 12.8;
        let post = n(&r, "post_tail") == 0. && n(&r, "post_lit") >= 12.8;
        let ok = pre
            && post
            && n(&r, "dq1") > 0.
            && n(&r, "dq2") > 0.
            && n(&r, "first") - n(&r, "first_control") >= 1.
            && n(&r, "return") - n(&r, "return_control") >= 1.;
        assert_eq!(i(&r, "registered"), ok as usize);
    }
    for r in table(&load(root, "occupation")) {
        close(n(&r, "back") - n(&r, "back_control"), n(&r, "extra_light"));
    }
    for r in table(&load(root, "antipodes")) {
        assert_eq!(n(&r, "peak_gap") > 0.1, !r["first_tenth"].is_empty());
    }
    for r in table(&load(root, "orientation")) {
        assert_eq!(r["unequal_difference"], "0");
        assert_eq!(r["unequal_exit"], "0");
        assert_eq!(r["changes"], "0");
        close(n(&r, "first_rest"), -n(&r, "second_rest"));
        close(n(&r, "bright1"), n(&r, "bright2"));
    }
}

fn network(root: &Path) {
    let data = load(root, "failures");
    let f = table(&data);
    let events = load(root, "returns");
    for q in table(&events).chunks_exact(256) {
        let same = |r: &Row| ["mode", "scale", "peer"].iter().all(|&k| r[k] == q[0][k]);
        let r = one(&f, |r| {
            same(r) && r["flight"] == "13" && r["gap"] == "4" && r["history"] == "0"
        });
        let mut extra = 0;
        let mut missed = 0;
        for e in q {
            let hit = n(e, "load") >= TOLL;
            assert_eq!(hit, e["effect"] == "1");
            extra += (hit && n(e, "prompt") == 0. && n(e, "foreign") == 0.) as usize;
            missed += (!hit && e["direct"] == "1" && n(e, "prompt") == 0.) as usize;
        }
        assert_eq!(extra, i(r, "unsupported"));
        assert_eq!(missed, i(r, "missed"));
        close(n(r, "actions"), total(q, "effect"));
        close(n(r, "delivered"), total(q, "foreign"));
    }
    let proc = load(root, "processes");
    let p = table(&proc);
    for r in p.iter().chain(&f) {
        close(n(r, "input"), n(r, "exit") + n(r, "remaining"));
        assert_eq!(i(r, "bytes"), i(r, "contacts") * 30 * 32);
        if r["peer"] == "pause" {
            assert!(r["first_vs_exit"].is_empty());
            assert_eq!(r["flags_vs_exit"], "0");
        }
    }
    for r in &p {
        if i(r, "contacts") == 256 {
            let old = one(&f, |t| {
                ["mode", "peer", "scale", "history", "flight", "gap"]
                    .into_iter()
                    .all(|k| t[k] == r[k])
            });
            for (&k, &v) in old {
                assert_eq!(v, r[k]);
            }
        }
    }
    let stream = load(root, "traffic");
    for q in table(&stream).chunks_exact(20) {
        let row = &q[0];
        if row["mode"] != "early" {
            assert_eq!(total(q, "unsolicited"), 0.);
        }
        if let Some(r) = p.iter().find(|r| {
            r["peer"] == "dead"
                && ["scale", "period", "mode", "gap"]
                    .into_iter()
                    .all(|k| r[k] == row[k])
        }) {
            close(total(q, "unsolicited"), n(r, "unsupported"));
        }
        for r in q {
            assert_eq!(n(r, "max_load") >= TOLL, i(r, "unsolicited") > 0);
        }
    }
    let text = load(root, "repair");
    let grid = table(&text);
    for r in &grid {
        close(n(r, "input"), n(r, "exit") + n(r, "stored"));
        if r["wire"] == "cut" && r["tap"] == "before" {
            let s = one(&grid, |s| {
                s["tap"] == "after"
                    && ["mode", "wire", "flight", "period", "gap", "scale", "peer"]
                        .iter()
                        .all(|&k| r[k] == s[k])
            });
            for k in [
                "actions",
                "unsupported",
                "offered",
                "missed",
                "changes",
                "peak_gap",
            ] {
                assert_eq!(r[k], s[k]);
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let path = match args.as_slice() {
        [_, p] => {
            if compare_tables::check("accord", FILES, strict) != ExitCode::SUCCESS {
                return ExitCode::FAILURE;
            }
            p
        }
        [_, flag, p] if flag == "--relations" => {
            println!("Relations only. No reproduction claim.");
            for &(name, count) in FILES {
                let text = load(Path::new(p), name);
                let saved = load(Path::new("docs/accord"), name);
                assert_eq!(saved.lines().next(), text.lines().next());
                compare_tables::table(strict, name, count, &text, &text).unwrap();
            }
            p
        }
        _ => {
            eprintln!("usage: check_accord [--relations] DIRECTORY");
            return ExitCode::FAILURE;
        }
    };
    let root = Path::new(path);
    motion(root);
    forks(root);
    eyes(root);
    register(root);
    network(root);
    println!(
        "Recovered optical fields, material work, controls, receiver decisions and process totals"
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguish_zero_and_small_residuals() {
        assert!(strict("twins", "dx", "0", "-0").is_err());
        assert!(strict("aperture", "largest", "0", "1e-16").is_err());
        assert!(strict("processes", "error", "0.1", "0.1").is_err());
        assert!(strict("trace", "q1", "NaN", "NaN").is_err());
        assert!(compare_tables::table(strict, "trace", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err());
    }
}
