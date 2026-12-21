#![forbid(unsafe_code)]
//! Compile directly with rustc. No aether-vigil code is linked.
//! First compare the reproduction with the archive, then test relations
//! between its raw readings, optical instruments and application records.
mod compare_tables;
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};
const FILES: &[(&str, usize)] = &[
    ("wake", 384),
    ("orders", 3395),
    ("motion", 9568),
    ("beats", 485),
    ("mechanics", 264),
    ("phase_scan", 6144),
    ("cost", 1440),
    ("prefixes", 1344),
    ("words", 2048),
    ("background", 1456),
    ("jitter", 216),
    ("strings", 6144),
    ("cover", 12),
    ("edges", 1600),
    ("spring", 4704),
    ("orbit", 3584),
    ("returns", 1344),
    ("paths", 308),
    ("aperture", 3456),
    ("pairs", 336),
    ("duet", 1568),
    ("dialogue", 10220),
    ("processes", 64),
];

fn compare(_: &str, k: &str, saved: &str, actual: &str) -> Result<f64, &'static str> {
    let Ok(x) = saved.parse::<f64>() else {
        return if saved == actual {
            Ok(0.)
        } else {
            Err("changed label")
        };
    };
    let y = actual.parse::<f64>().map_err(|_| "not numeric")?;
    if !(x.is_finite() && y.is_finite()) {
        return Err("non-finite");
    }
    if matches!(
        k,
        "error" | "max_error" | "pressure_error" | "power_error" | "power_difference"
    ) && (!(0.0..1e-9).contains(&x) || !(0.0..1e-9).contains(&y))
    {
        return Err("conservation error outside envelope");
    }
    if !saved.contains('e')
        || matches!(
            k,
            "radius" | "phase_band" | "level" | "link" | "loss" | "phase"
        )
    {
        return if saved == actual {
            Ok(0.)
        } else {
            Err("changed outcome, setting or mask")
        };
    }
    let diff = (x - y).abs();
    let tolerance = if matches!(
        k,
        "error" | "max_error" | "pressure_error" | "power_error" | "power_difference"
    ) {
        1e-10
    } else {
        5e-9 * x.abs().max(y.abs()) + 1e-14
    };
    if diff > tolerance {
        return Err("reading outside envelope");
    }
    Ok(diff)
}
type Row<'a> = BTreeMap<&'a str, &'a str>;
fn load(p: &Path, name: &str) -> String {
    fs::read_to_string(p.join(format!("{name}.csv"))).unwrap()
}
fn table(s: &str) -> Vec<Row<'_>> {
    let mut lines = s.lines();
    let header = lines.next().unwrap().split(',');
    lines
        .map(|r| header.clone().zip(r.split(',')).collect())
        .collect()
}
fn n(r: &Row, k: &str) -> f64 {
    let x = r[k].parse::<f64>().unwrap();
    assert!(x.is_finite());
    x
}
fn i(r: &Row, k: &str) -> usize {
    r[k].parse().unwrap()
}
fn yes(r: &Row, k: &str) -> bool {
    r[k].parse().unwrap()
}
fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() < 2e-9 * (1. + x.abs().max(y.abs())),
        "{x} != {y}"
    );
}

const FLOOR: f64 = 1. / 4096.;
fn sum(q: &[Row], k: &str) -> usize {
    q.iter().map(|x| i(x, k)).sum()
}
fn one<'a>(q: &'a [Row], f: impl Fn(&Row) -> bool) -> &'a Row<'a> {
    let mut rows = q.iter().filter(|x| f(x));
    let r = rows.next().unwrap();
    assert!(rows.next().is_none());
    r
}
/// Reconstruct all 9,568 contacts using trigonometry and explicit scalar
/// components. Recover the circular pressure without using a beam splitter.
fn motion(p: &Path) {
    let s = load(p, "motion");
    let q = table(&s);
    let mut x = [0_f64; 4];
    let mut y = x;
    for r in q {
        if i(&r, "t") == 1 {
            x = [0.; 4];
            y = x;
        }
        for (a, b) in x.iter_mut().zip([n(&r, "h"), 0., n(&r, "v"), 0.]) {
            *a = (7. / 8.0_f64).sqrt() * *a + (1. / 8.0_f64).sqrt() * b;
        }
        for z in [&mut x, &mut y] {
            let (s, c) =
                (2. * (0.05 + z.iter().map(|v| v * v).sum::<f64>() / 16.).atan()).sin_cos();
            for j in [0, 2] {
                (z[j], z[j + 1]) = (c * z[j] - s * z[j + 1], s * z[j] + c * z[j + 1]);
            }
        }
        let k = (63. / 64.0_f64).sqrt();
        for j in 0..4 {
            (x[j], y[j]) = (
                k * x[j] + y[j] / 8.,
                (k * y[j] - x[j] / 8.) * (31. / 32.0_f64).sqrt(),
            );
        }
        for (key, value) in ["nx", "ny", "nu", "nv", "fx", "fy", "fu", "fv"]
            .into_iter()
            .zip(x.into_iter().chain(y))
        {
            assert!((n(&r, key) - value).abs() < 2e-10);
        }
        let [a, b, c, d] = y;
        let delta = 2. * (b * c - a * d) / 31.;
        let tap = y.into_iter().map(|v| v * v).sum::<f64>() / 31.;
        close(tap, n(&r, "l") + n(&r, "r"));
        close(delta, n(&r, "r") - n(&r, "l"));
        close(n(&r, "out_plus"), (delta - FLOOR).max(0.));
        close(n(&r, "out_minus"), (-delta - FLOOR).max(0.));
        close(
            n(&r, "arm"),
            if delta.abs() > FLOOR {
                delta.signum()
            } else {
                0.
            },
        );
        close(n(&r, "left") + n(&r, "escaped"), n(&r, "input"));
    }
}
fn orders(p: &Path) {
    let s = load(p, "wake");
    let w = table(&s);
    let mut count = 0;
    for r in &w {
        match r["case"] {
            "early" => {
                assert_eq!(i(r, "first"), 40);
                count += usize::from(yes(r, "old_by16"));
            }
            "one" => assert_eq!(i(r, "first"), 40),
            "late" => assert!(i(r, "first") > 0 && !yes(r, "old_by16")),
            "flat" | "dark" => assert_eq!(i(r, "first"), 0),
            _ => {}
        }
    }
    assert_eq!(count, 34);
    let s = load(p, "orders");
    let q = table(&s);
    for r in &q {
        let a = n(r, "plus");
        let b = n(r, "minus");
        assert_eq!(
            r["verdict"],
            match (a > 0., b > 0.) {
                (true, false) => "hv",
                (false, true) => "vh",
                (true, true) => "both",
                _ => "quiet",
            }
        );
        close(
            n(r, "input"),
            a + b + n(r, "reflected") + n(r, "left") + n(r, "dump"),
        );
        if !matches!(r["case"], "hv" | "vh")
            || matches!(r["law"], "still" | "separate")
            || i(r, "gap") == 0
        {
            assert_eq!(r["verdict"], "quiet");
        }
    }
    for case in ["hv", "vh"] {
        let mut counts = [0; 4];
        for r in q
            .iter()
            .filter(|x| x["law"] == "live" && x["case"] == case && i(x, "gap") > 0)
        {
            counts[match r["verdict"] {
                "both" => 2,
                "quiet" => 3,
                v if v == case => 0,
                _ => 1,
            }] += 1;
            assert!(n(r, "left") < FLOOR);
        }
        assert_eq!(counts, [18, 20, 12, 46]);
    }
    let s = load(p, "cost");
    let q = table(&s);
    let rich: Vec<_> = q
        .iter()
        .filter(|r| n(r, "after2") > n(r, "input2"))
        .collect();
    assert_eq!(rich.len(), 2);
    for r in rich {
        assert_eq!((i(r, "gap"), i(r, "first")), (4, 7));
        assert!(n(r, "after2") > 1.1 * n(r, "input2"));
    }
    let s = load(p, "phase_scan");
    let q = table(&s);
    for x in q.chunks_exact(192) {
        let mut votes = [0; 4];
        for r in x {
            votes[match r["verdict"] {
                "quiet" => 2,
                "both" => 3,
                k if k == r["case"] => 0,
                _ => 1,
            }] += 1;
        }
        if x[0]["mode"] == "joint" {
            assert_eq!(votes, [36, 40, 92, 24]);
        }
    }
    let vote = |correct: bool| {
        q.iter()
            .filter(|r| {
                r["mode"] == "relative"
                    && matches!(r["verdict"], "hv" | "vh")
                    && (r["case"] == r["verdict"]) == correct
            })
            .count()
    };
    assert_eq!((vote(true), vote(false)), (588, 588));
}
fn streams(p: &Path) {
    let s = load(p, "prefixes");
    let q = table(&s);
    assert_eq!(sum(&q, "same_contacts"), 113760);
    for r in &q {
        assert_eq!(i(r, "third"), i(r, "same_contacts") + 1);
        assert_eq!(i(r, "third"), i(r, "gap") + i(r, "wait") + 1);
    }
    assert_eq!(
        q.iter()
            .filter(|r| i(r, "paid_before") > 0 && r["stop"] != r["continued"])
            .count(),
        148
    );
    let s = load(p, "words");
    let q = table(&s);
    let t = load(p, "strings");
    let runs = table(&t);
    for (j, row) in q.iter().enumerate() {
        let changes = row["word"]
            .as_bytes()
            .windows(2)
            .filter(|a| a[0] != a[1])
            .count();
        assert_eq!(changes, i(row, "changes"));
        assert_eq!(
            changes,
            i(row, "hits") + i(row, "misses") + i(row, "both") + i(row, "silent")
        );
        assert_eq!(
            i(row, "paid"),
            i(row, "correct_contacts") + i(row, "wrong_contacts") + i(row, "stale")
        );
        let set = &runs[3 * j..3 * j + 3];
        for r in set {
            assert_eq!(row["spacing"], r["spacing"]);
            assert_eq!(
                usize::from_str_radix(&row["word"].replace('H', "0").replace('V', "1"), 2).unwrap(),
                i(r, "sequence")
            );
            assert_eq!(i(r, "changes"), changes);
            assert_eq!(i(r, "excursions"), i(row, "episodes"));
            assert_eq!(i(r, "timing_difference"), 0);
            close(n(r, "power"), n(row, "energy"));
        }
        assert_eq!(set[0]["exact"], set[1]["inverse"]);
        assert_eq!(set[0]["exact"], set[2]["exact"]);
        if row["spacing"] == "36" {
            assert_eq!(changes, i(row, "hits"));
            assert!(yes(&set[0], "exact"));
            assert_eq!(i(row, "stale"), 0);
        }
        if row["spacing"] == "24" {
            assert_eq!(changes, i(row, "misses"));
        }
    }
    let s = load(p, "cover");
    for r in table(&s) {
        let k = i(&r, "depth") as u32;
        let a = 2 * (i(&r, "longest") - i(&r, "shortest") + 1);
        assert_eq!(i(&r, "tests"), 2 * (a.pow(k + 1) - 1) / (a - 1));
        assert_eq!(i(&r, "edges"), a.pow(k + 1));
        assert_eq!(
            yes(&r, "closed"),
            i(&r, "open_edges") + i(&r, "bad_centers") + i(&r, "uncertain") == 0
        );
        if r["shortest"] == "35" && r["longest"] == "38" {
            assert!(yes(&r, "closed"));
        }
    }
    let s = load(p, "edges");
    let q = table(&s);
    for r in &q {
        close(n(r, "margin"), n(r, "pressure").abs() - FLOOR);
        close(n(r, "energy"), n(r, "margin").max(0.));
        if r["case"] == "short" {
            assert!(n(r, "margin") < 0.);
        }
    }
    let s = load(p, "jitter");
    let q = table(&s);
    for r in &q {
        assert_eq!(
            1023,
            ["hits", "misses", "both", "silent", "quiet_repeats", "stale"]
                .iter()
                .map(|k| i(r, k))
                .sum::<usize>()
        );
    }
    let wide = one(&q, |r| {
        r["law"] == "live"
            && r["shortest"] == "34"
            && r["longest"] == "38"
            && r["phase_band"] == "0"
    });
    assert!(yes(wide, "exact") && i(wide, "hits") == 491);
}
fn continuous(p: &Path) {
    let s = load(p, "spring");
    let physical = table(&s);
    let raw = load(p, "orbit");
    let q = table(&raw);
    for r in &physical {
        close(n(r, "input"), n(r, "spent") + n(r, "stored"));
        if r["case"] == "hh" {
            assert_eq!(r["verdict"], "quiet");
        }
    }
    for chunk in q.chunks_exact(256) {
        let a = &chunk[0];
        let law = one(&physical, |r| {
            r["pace"] == a["pace"]
                && r["case"] == a["case"]
                && i(r, "gap") == 4
                && i(r, "strength") == 32
                && n(r, "link") == 1. / 64.
        });
        let mut totals = [0.; 2];
        let mut prev = 0;
        let mut runs = 0;
        for r in chunk {
            close(n(r, "load"), n(r, "h").powi(2) + n(r, "v_in").powi(2));
            close(n(r, "spent") + n(r, "left"), n(r, "input"));
            let (u, v) = (n(r, "plus"), n(r, "minus"));
            assert!(u * v == 0.);
            totals[0] += u;
            totals[1] += v;
            let side = if u > 0. {
                1
            } else if v > 0. {
                -1
            } else {
                0
            };
            runs += usize::from(side != prev && side != 0);
            prev = side;
        }
        assert_eq!(runs, i(law, "episodes"));
        close(totals[0], n(law, "right"));
        close(totals[1], n(law, "left"));
        assert_eq!(law["verdict"], law["case"]);
    }
}
fn paths(p: &Path) {
    let s = load(p, "returns");
    let q = table(&s);
    for r in &q {
        close(n(r, "input"), n(r, "spent") + n(r, "left"));
        if r["loss"] == "0" && r["phase"] == "0" && i(r, "flight") == 13 {
            assert!(n(r, "field_error") < 1e-12);
        }
        assert_eq!(i(r, "bytes"), i(r, "contacts") * 28 * 32);
    }
    let s = load(p, "aperture");
    let views = table(&s);
    for group in views.chunks_exact(192) {
        let truth = one(&q, |r| {
            r["pace"] == "even" && r["gap"] == group[0]["gap"] && r["case"] == group[0]["case"]
        });
        let mut emitted = vec![];
        let mut charge = 0.;
        let mut actions = 0;
        let mut black = 0;
        for r in group {
            let z = n(r, "load");
            close(
                n(r, "mouth") + n(r, "spare"),
                n(r, "self_return") + n(r, "expected") * 8.,
            );
            if truth["loss"] == "0" && truth["phase"] == "0" && truth["flight"] == "13" {
                close(z, n(r, "expected"));
            }
            let t = emitted.len();
            if t >= 13 {
                close(n(r, "reference"), emitted[t - 13] / 8.);
            }
            emitted.push(n(r, "plus") + n(r, "minus"));
            assert_eq!(yes(r, "act"), z >= FLOOR / 32.);
            actions += usize::from(yes(r, "act"));
            black += usize::from(
                n(r, "self_return") > 0. && n(r, "foreign") > 0. && n(r, "mouth") == 0.,
            );
            charge += z;
        }
        close(n(truth, "load"), charge);
        assert_eq!(
            (i(truth, "actions"), i(truth, "blackout")),
            (actions, black)
        );
    }
    let s = load(p, "pairs");
    let q = table(&s);
    for r in &q {
        assert_eq!(yes(r, "identical"), i(r, "common_contacts") == 192);
        if yes(r, "identical") {
            assert_eq!(i(r, "actions_left"), i(r, "actions_right"));
        }
        if r["pace"] == "even" && r["left"] == "dead" {
            assert!(yes(r, "identical"));
            close(n(r, "returned_left"), n(r, "blocked_right"));
        }
    }
    let s = load(p, "processes");
    let q = table(&s);
    assert_eq!(
        (
            sum(&q, "a_contacts"),
            sum(&q, "b_contacts"),
            sum(&q, "exits")
        ),
        (12288, 6229, 24)
    );
    for r in &q {
        if yes(r, "optical_equal") {
            assert!(yes(r, "effect_equal"));
        }
        if r["case"] == "held" {
            assert_eq!(i(r, "relic_prefix"), 192);
        }
        if r["pace"] == "even" && r["gap"] == "4" {
            match r["case"] {
                "replacement" => assert!(
                    yes(r, "optical_equal") && i(r, "missed") == 14 && n(r, "received_b") > 0.
                ),
                "absent" => assert_eq!(i(r, "unbacked"), 14),
                "relic" => assert_eq!(i(r, "after_exit"), 2),
                "resume" => assert_eq!(i(r, "relic_prefix"), 58),
                _ => {}
            }
        }
        if r["case"] == "eclipse" && i(r, "gap") == 25 {
            assert!(yes(r, "same_as_absent") && i(r, "blackout") == 13);
        }
    }
}
fn exchange(p: &Path) {
    let s = load(p, "duet");
    let q = table(&s);
    let (mut releases, mut old, mut alters, mut arms) = (0, 0, 0, 0);
    for r in &q {
        close(n(r, "spent") + n(r, "left"), n(r, "input"));
        close(n(r, "b_arrival") / 16., n(r, "b_received"));
        let needed = n(r, "b_sent") > 0.
            && n(r, "old_alone") == 0.
            && n(r, "peer_alone") == 0.
            && n(r, "neither") == 0.;
        assert_eq!(needed, yes(r, "required"));
        assert!(!yes(r, "exceeds") && n(r, "b_sent") <= n(r, "b_arrival"));
        assert_eq!(needed, n(r, "a_arrival") > 0.);
        releases += usize::from(needed);
        old += usize::from(n(r, "b_sent") > n(r, "b_received"));
        alters += usize::from(i(r, "first_echo") != 0);
        arms += usize::from(i(r, "arm_changes") != 0);
    }
    assert_eq!((releases, old, alters, arms), (283, 19, 262, 39));
    let s = load(p, "dialogue");
    let q = table(&s);
    for r in &q {
        close(n(r, "report"), 4. * n(r, "routed"));
    }
    let a = |kind: &str| {
        q.iter()
            .filter(|r| r["score"] == "switch" && r["side"] == "0" && r["variant"] == kind)
            .collect::<Vec<_>>()
    };
    let moves: Vec<_> = a("full")
        .into_iter()
        .zip(a("one_way"))
        .filter(|(x, y)| x["arm"] != y["arm"])
        .map(|(x, _)| i(x, "n"))
        .collect();
    assert_eq!(moves, [85, 88]);
}

fn main() -> ExitCode {
    let check = compare_tables::check("vigil", FILES, compare);
    if check != ExitCode::SUCCESS {
        return check;
    }
    let d = std::env::args_os().nth(1).unwrap();
    let p = Path::new(&d);
    motion(p);
    orders(p);
    streams(p);
    continuous(p);
    paths(p);
    exchange(p);
    println!("Recovered signed motion, pressure, stream controls, route budgets and paired interventions");
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_and_parameters_have_no_tolerance() {
        for (k, x, y) in [
            ("gap", "1", "1.0"),
            ("case", "absent", "eclipse"),
            ("optical_equal", "true", "false"),
            ("phase", "0", "0.00"),
            ("radius", "1e-6", "1.00000000001e-6"),
        ] {
            assert!(compare("file", k, x, y).is_err());
        }
    }
    #[test]
    fn reject_bad_measurements() {
        assert!(compare("file", "error", "1e-10", "NaN").is_err());
        assert!(compare("file", "error", "1e-9", "1e-9").is_err());
        assert!(compare("file", "load", "1e-4", "1.001e-4").is_err());
        assert!(compare_tables::table(compare, "file", 1, "a,b\n1,2\n", "a,b\n1,2,3\n").is_err());
    }
}
