#![forbid(unsafe_code)]
//! Compare every cell, then check selected physical claims in both directories.
mod compare_tables;

use std::{collections::BTreeMap, env, fs, path::Path, process::ExitCode};

const TABLES: &[(&str, usize)] = &[
    ("after", 8),
    ("audit", 72),
    ("bias", 56),
    ("breath", 3078),
    ("cartesian", 96),
    ("circuit", 80),
    ("engage", 24),
    ("flight", 40),
    ("horizon", 40),
    ("intervals", 84),
    ("limits", 64),
    ("mask", 24),
    ("merged", 18),
    ("onset", 30),
    ("order", 582),
    ("path", 288),
    ("press", 390),
    ("relay", 142),
    ("seated", 240),
    ("sections", 2),
    ("serial", 4),
    ("single", 12),
    ("split", 126),
    ("standby", 10),
    ("stroke", 2000),
    ("trio", 108),
];
const E: f64 = 0.00024413689976654387;

fn compare(t: &str, k: &str, x: &str, y: &str) -> Result<f64, &'static str> {
    if [x, y]
        .iter()
        .any(|s| s.is_empty() || s.parse::<f64>().is_ok_and(|n| !n.is_finite()))
    {
        return Err("empty or non-finite cell");
    }
    if x == y {
        return Ok(0.);
    }
    if !(x.contains('.') && y.contains('.'))
        || matches!(
            k,
            "gap"
                | "zeta"
                | "depth"
                | "force"
                | "path"
                | "drag"
                | "skew"
                | "place"
                | "shift"
                | "dose"
                | "half_speed"
                | "cut"
        )
        || (k == "drift" && t != "order")
        || (k == "rear" && t != "onset" && t != "stroke")
    {
        return Err("changed control, event, precision or missing value");
    }
    let a = x.parse::<f64>().map_err(|_| "bad reference")?;
    let b = y.parse::<f64>().map_err(|_| "bad measurement")?;
    if matches!(
        k,
        "work"
            | "first"
            | "work_1"
            | "work_2"
            | "extra"
            | "quiet"
            | "work_at_cut"
            | "release_work"
            | "work_at_release"
            | "total"
    ) && ((a > 0.) != (b > 0.))
    {
        return Err("changed delivery");
    }
    let tol = match k {
        "left" | "right" | "reverse_left" | "reverse_right" | "delta" | "entry" | "exit_l"
        | "exit_r" | "tap_l" | "tap_r"
            if t != "circuit" && t != "flight" =>
        {
            2e-14
        }
        "u" if t == "mask" => 3e-11,
        "rear" | "power" | "thrust" | "thrust_l" | "thrust_r" | "first_rate" | "speed_l"
        | "speed_r" | "ray_speed" | "scaled" => 2e-8,
        "vibration" | "quiet" | "extra" | "quiet_bound" | "extra_bound" | "work_at_cut"
        | "release_work" | "work_at_release" => 3e-14,
        _ => 3e-11,
    };
    let error = (a - b).abs();
    if error > tol {
        return Err("replay outside tolerance");
    }
    Ok(error)
}

struct Row(BTreeMap<String, String>);
impl Row {
    fn s(&self, key: &str) -> &str {
        &self.0[key]
    }
    fn v(&self, key: &str) -> f64 {
        let y = self.s(key).parse::<f64>().unwrap();
        assert!(y.is_finite());
        y
    }
}
fn rows(dir: &Path, t: &str) -> Vec<Row> {
    let data = fs::read_to_string(dir.join(format!("{t}.csv"))).unwrap();
    let mut lines = data.lines();
    let head = lines.next().unwrap();
    lines
        .map(|line| {
            Row(head
                .split(',')
                .zip(line.split(','))
                .map(|(k, v)| (k.into(), v.into()))
                .collect())
        })
        .collect()
}
fn near(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() <= tol, "{x} versus {y}");
}

fn audit(dir: &Path) {
    let polar = rows(dir, "audit");
    let ordinary = rows(dir, "cartesian");
    for n in [64, 128, 256, 512] {
        let mut worst = [0_f64; 3];
        let p = polar.iter().filter(|r| r.v("n") == n.min(256) as f64);
        let q = ordinary.iter().filter(|r| r.v("n") == n as f64);
        let mut total = 0;
        for (x, y) in p.zip(q) {
            total += 1;
            assert_eq!(x.s("kind"), y.s("kind"));
            for key in ["alpha_pi", "zeta", "gap"] {
                assert_eq!(x.v(key), y.v(key));
            }
            for (k, i) in [
                ("left", 0),
                ("right", 0),
                ("entry", 1),
                ("exit_l", 1),
                ("exit_r", 1),
                ("loss", 2),
            ] {
                worst[i] = worst[i].max((x.v(k) - y.v(k)).abs());
            }
        }
        assert_eq!(total, 24);
        let h = 64. / n as f64;
        assert!(
            worst[0] < 1.1e-11 * h.powi(4)
                && worst[1] < 4e-12 * h.powi(4)
                && worst[2] < 2e-14 * h.powi(3)
        );
        if n == 512 {
            println!("Independent rays, max errors in energy, time and loss  {worst:?}");
        }
    }
}

fn optics(dir: &Path) {
    for r in rows(dir, "order") {
        let v = |k| r.v(k);
        near(v("delta"), v("left") - v("right"), 1e-18);
        near(v("delta"), 8. / 128. * v("drift"), 2e-17);
        near(
            2. * E,
            v("left") + v("right") + v("vibration") + v("loss") + v("drift").powi(2) / 256.,
            6e-15,
        );
        if v("gap") == 0. {
            assert_eq!(v("delta"), 0.);
        } else if r.s("kind") == "free" {
            assert_eq!(r.s("bin32"), "tie");
        } else {
            assert!(v("delta") * v("gap") > 0.);
        }
        if v("gap").abs() == 0.875 {
            assert!(v("first_rate") < 0. && v("overlap") > 0.);
        }
    }
    let mut misses = 0;
    for r in rows(dir, "mask") {
        if r.s("bracketed") == "true" {
            assert!(r.v("at_minus") * r.v("at_plus") < 0.);
            near(r.v("left"), r.v("right"), 1e-16);
            near(r.v("reverse_left"), r.v("right"), 1e-16);
            near(r.v("reverse_right"), r.v("left"), 1e-16);
        } else {
            misses += 1;
        }
    }
    assert_eq!(misses, 3);
    for r in rows(dir, "split") {
        for k in ["one_residual", "two_residual"] {
            near(r.v(k), 0., 2e-12);
        }
        if r.s("kind") == "point" {
            near(r.v("one_v"), r.v("two_v"), 1e-13);
        }
    }
    for r in rows(dir, "merged") {
        for (a, b) in [
            ("pair_v", "matched_v"),
            ("pair_exit", "matched_exit"),
            ("pair_out", "matched_out"),
        ] {
            near(r.v(a), r.v(b), 1e-15);
        }
    }
    for r in rows(dir, "limits") {
        if r.v("dose") == E / 16. {
            near(r.v("scaled"), r.v("weak"), 0.00032);
        }
    }
}

fn materials(dir: &Path) {
    for r in rows(dir, "sections") {
        assert_eq!(r.v("span") == 111., r.v("available") < r.v("barrier"));
        assert!(r.v("first_possible") > 0.5);
    }
    for r in rows(dir, "seated") {
        if r.v("available") <= r.v("barrier") || r.v("drag") == 0. {
            assert_eq!(r.v("work"), 0.);
        }
        if r.v("depth") == 9. / 2048. && r.v("drag") == 4096. {
            assert_eq!(
                r.v("work") > 0.,
                r.v("span") == 112. && r.v("rear") >= 1024.
            );
        }
    }
    for r in rows(dir, "serial") {
        assert_eq!(
            r.v("work") > 0.,
            r.s("loaded") == "true" && r.s("path") == "BFB"
        );
    }
    for r in rows(dir, "trio") {
        if r.v("lead") == 0. && r.v("rear") == 128. {
            assert_eq!(r.v("h"), 0.);
            assert_eq!(r.v("work"), 0.);
            near(
                r.v("joint_time"),
                std::f64::consts::PI / 128_f64.sqrt(),
                2e-10,
            );
        }
    }
    for r in rows(dir, "onset") {
        assert_eq!(r.v("work") > 0., r.v("unloaded") > r.v("depth"));
        if r.v("rear") == 172. {
            near(r.v("work"), 1.49891e-8, 1e-12);
        }
    }
    for r in rows(dir, "engage") {
        let d = r.v("depth_units") as usize;
        assert_eq!(r.v("contacts"), 1.);
        assert_eq!(r.v("engagements"), [1., 1., 1., 2., 1., 0.][d - 36]);
        assert_eq!(r.v("deliveries"), [2., 2., 2., 2., 1., 0.][d - 36]);
        for i in 1..=r.v("deliveries") as usize {
            let begin = r.v(&format!("begin_{i}"));
            let end = r.v(&format!("end_{i}"));
            assert!(begin >= r.v("touch") && begin < end && end <= r.v("release"));
            let j = i.min(r.v("engagements") as usize);
            assert!(
                begin >= r.v(&format!("on_{j}")) - 1e-12 && end <= r.v(&format!("off_{j}")) + 1e-12
            );
        }
        if d == 39 {
            assert!(r.v("off_1") < r.v("on_2") && r.v("off_2") < r.v("release"));
        }
    }
    for r in rows(dir, "horizon") {
        let u = r.v("die");
        let speed = 2.625 * u - r.v("momentum");
        near(r.v("speed"), speed, 1e-12);
        near(
            r.v("required"),
            0.5 * (2.625 * u * u + speed * speed),
            1e-12,
        );
        near(
            r.v("extension"),
            2. / 2.125 * (2. * r.v("remaining")).sqrt(),
            1e-12,
        );
        let test = u >= 0.
            && (0. ..=4.).contains(&speed)
            && r.v("required") > r.v("remaining")
            && r.v("gap") > r.v("extension");
        assert_eq!(r.s("excluded") == "true", test);
        if r.v("cut") == 48. {
            assert!(test);
            assert!(
                r.v("required") - r.v("remaining") > 0.04 && r.v("gap") - r.v("extension") > 0.32
            );
            if r.s("start") == "launch" {
                assert_eq!(r.v("contacts"), 2.);
                assert_eq!(r.v("deliveries"), if r.v("force") == 4. { 1. } else { 2. });
            } else {
                assert_eq!(r.v("contacts"), 1.);
                assert_eq!(r.v("deliveries"), if r.v("span") == 111. { 0. } else { 2. });
            }
        }
    }
    let events = rows(dir, "intervals");
    for r in rows(dir, "circuit") {
        let mut total = 0.;
        let mut count = 0;
        for x in &events {
            if ["start", "span", "port", "force", "n"]
                .iter()
                .all(|k| r.s(k) == x.s(k))
            {
                assert!(x.v("begin") < x.v("end") && x.v("work") > 0.);
                count += 1;
                total += x.v("work");
            }
        }
        near(r.v("work"), total, 1e-13);
        near(
            r.v("initial"),
            r.v("loss") + r.v("work") + r.v("remaining"),
            8e-10,
        );
        assert_eq!(r.v("deliveries"), count as f64);
        if r.s("start") == "third" {
            assert_eq!(count, if r.v("span") == 112. { 2 } else { 0 });
        } else {
            assert_eq!(
                count,
                if r.s("port") == "closed" && r.v("force") == 2. {
                    2
                } else {
                    1
                }
            );
        }
    }
}
fn load(dir: &Path) {
    let replies = rows(dir, "after");
    for (a, b) in replies[..4].iter().zip(&replies[4..]) {
        for k in ["left", "right", "release", "tap_l", "tap_r", "amplitude"] {
            assert_eq!(a.v(k), b.v(k));
        }
        assert!(a.v("peak_before") < a.v("depth") && a.v("amplitude") > a.v("depth"));
        assert!(b.v("amplitude") < b.v("depth"));
        assert!(a.v("release") < a.v("first_work") && a.v("first_work") < a.v("tap_l"));
        assert_eq!(a.v("work_at_release"), 0.);
        assert!(a.v("work_at_cut") > 0. && b.v("work_at_cut") == 0.);
        near(a.v("predicted"), a.v("first_work"), 2e-12);
    }
    for r in rows(dir, "single") {
        assert_eq!(r.v("work"), 0.);
        assert!(r.v("peak") < r.v("depth") && r.v("vibration") < r.v("barrier"));
    }
    for r in rows(dir, "press") {
        if r.v("depth") == 0.95e-6 && r.v("zeta") == 0. && r.v("gap").fract() == 0. {
            assert_eq!(r.v("work") > 0., r.v("gap") % 2. == 0.);
        }
    }
    for r in rows(dir, "path") {
        if r.v("zeta") == 0. && r.v("depth") == 0.95e-6 {
            if r.v("path") == 1. {
                assert!(r.v("extra") < r.v("quiet") && r.v("extra_bound") == 0.);
            }
            if r.v("path") == 2. {
                assert!(r.v("extra") > 11. * (r.v("quiet") + r.v("quiet_bound")));
            }
        }
    }
    let mut false_positive = false;
    let mut false_negative = false;
    for r in rows(dir, "standby") {
        let w = 2. * E - (r.v("left") + r.v("right")) >= 2_f64.powi(-21);
        assert_eq!(r.s("tag"), if w { "W" } else { "T" });
        assert_eq!(r.s("decision"), if w { "original" } else { "copy" });
        assert_eq!(r.v("cost"), if w { 0. } else { 2. * E });
        false_positive |= w && r.v("first") + r.v("quiet") == 0.;
        false_negative |= !w && r.v("first") > 0.;
    }
    assert!(false_positive && false_negative);
}

fn inspect(dir: &Path) {
    for &(name, _) in TABLES {
        for r in rows(dir, name) {
            if r.0.contains_key("de") {
                assert!(r.v("de").abs() < 8e-10 && r.v("dp").abs() < 1e-12);
            }
        }
    }
    audit(dir);
    optics(dir);
    materials(dir);
    load(dir);
}

fn main() -> ExitCode {
    let code = compare_tables::check("bellows", TABLES, compare);
    if code == ExitCode::SUCCESS {
        inspect(Path::new("docs/bellows"));
        inspect(Path::new(&env::args_os().nth(1).unwrap()));
        println!("Optics, contact, remaining work and both client errors agree");
    }
    code
}
