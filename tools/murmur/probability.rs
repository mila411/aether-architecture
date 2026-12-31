//! An independent marginal density integral and a second counting pass.
use super::{close, near, visit, Row};
use std::{collections::BTreeMap, f64::consts::PI};

/// Cartesian first-coordinate density on the unit sphere in even
/// dimension d. The density constant starts at 1/pi for a circle.
fn tail(d: usize, e: f64, g: f64, h: f64) -> f64 {
    let a = h / (g * (2. * e).sqrt());
    if a >= 1. {
        return 0.;
    }
    let c = (1..d / 2).fold(1. / PI, |q, k| q * k as f64 / (k as f64 - 0.5));
    let dx = (1. - a) / 2048.;
    let mut s = 0.;
    for j in 0..2048 {
        let x = a + dx * j as f64;
        let weight = if j == 0 {
            1.
        } else if j % 2 == 1 {
            4.
        } else {
            2.
        };
        s += weight * (1. - x * x).powf(0.5 * (d as f64 - 3.));
    }
    2. * c * dx * s / 3.
}
/// Sum the portions of the two-cap intersection in equal angular sectors.
fn both(r: Row) -> f64 {
    const N: usize = 262144;
    let radius = (2. * r.f("energy")).sqrt();
    let theta = r.f("rho").acos();
    let mut total = 0.;
    for i in 0..N {
        let a = 2. * PI * (i as f64 + 0.5) / N as f64;
        let min = (r.f("h_gain") * a.cos()).min(r.f("l_gain") * (a - theta).cos());
        if min * radius > 1. {
            total += (1. - (min * radius).powi(-2)).powi((r.u("d") / 2 - 1) as i32);
        }
    }
    total / N as f64
}
fn geometry() {
    visit("chances", |r| {
        let d = r.u("d");
        for side in ["h", "l"] {
            let gain = r.f(&format!("{side}_gain"));
            let p = r.f(&format!("{side}_tail"));
            close(tail(d, r.f("energy"), gain, 1.), p, 2e-11);
            assert!(r.f("both") <= p * 0.5 + 1e-14);
        }
        if r.f("time") == 10. {
            assert!(r.f("old_h") > 1. && r.f("old_l") > 1.);
            close(both(r) / r.f("both"), 1., 2e-6);
        }
        if r.s("ensemble") == "Whole" {
            near(r.f("rho"), 0.);
            near(r.f("h_gain"), 1.);
            near(r.f("l_gain"), 1.);
        }
    });
    visit("bounds", |r| {
        let (h, e, a) = (r.f("level"), r.f("energy"), r.f("angle"));
        close(r.f("initial"), tail(464, e, 1., h), 2e-11);
        let cos = |v: f64| (1. - h * h / (2. * e * v.cos().powi(2))).max(0.).powi(231);
        let p = r.f("one_entry");
        assert!(p >= a / PI * cos(a / 2.) - 1e-14 && p <= a / PI * cos(0.) + 1e-14);
        near(r.f("initial") + 128. / r.f("dt") * p, r.f("expected"));
        near(r.f("bound"), r.f("expected").min(1.));
        if r.s("sensor") == "load" {
            assert!(r.f("press_bound") + 1e-10 >= r.f("expected"));
        }
    });
}

fn words() {
    let mut rows = BTreeMap::new();
    let mut best = BTreeMap::new();
    visit("episodes", |r| {
        assert!(r.f("error") < 1e-10 && r.f("bath") <= r.f("energy") + 1e-10);
        if r.f("time") <= 10. {
            let values = [r.f("hand"), r.f("tip")];
            let signs = values.map(|v| i8::from(v >= 1.) - i8::from(v <= -1.));
            let frames = rows.entry(r.s("case").to_string()).or_insert_with(Vec::new);
            assert_eq!(r.f("time") * 4., frames.len() as f64);
            frames.push(signs);
            let label = r.s("case");
            if label == "written" || label.ends_with("_longest") {
                assert!(values.iter().all(|v| (v.abs() - 1.).abs() > 0.006));
            }
            if let Some(name) = label.strip_suffix("_longest") {
                best.insert(name.to_string(), r.u("seed"));
            }
        }
    });
    let mut matches = BTreeMap::new();
    let mut counts = BTreeMap::new();
    visit("matches", |r| {
        assert!(r.f("h_now") >= 1. && r.f("l_now") >= 1.);
        assert_eq!(r.s("kind"), "conditioned");
        let count = counts.entry(r.s("ensemble").to_string()).or_insert(0);
        assert_eq!(r.u("seed"), *count);
        *count += 1;
        if r.i("history_end") == 41 {
            let rec = matches
                .entry(r.s("ensemble").to_string())
                .or_insert((r.u("seed"), 0));
            rec.1 += 1;
            assert_eq!((r.i("h_mark"), r.i("l_mark")), (32, 40));
        }
    });
    for (label, n) in [("Whole", 11), ("Seated", 64), ("Bath", 69)] {
        assert_eq!(counts[label], 512);
        assert_eq!(matches[label], (best[label], n));
        assert_eq!(rows[&format!("{label}_longest")], rows["written"]);
    }
    let word = &rows["written"];
    assert_eq!(word.len(), 41);
    for (j, pair) in word.iter().enumerate() {
        assert_eq!(*pair, [i8::from(j >= 32), i8::from(j == 40)]);
    }

    // A whole-chamber word can only end in ++. Its last pair alone
    // bounds every candidate start, even for overlapping windows.
    let mut last = None;
    visit("chances", |r| {
        if r.s("ensemble") == "Whole" && r.f("time") == 10. {
            assert!(last.replace(r.f("both")).is_none());
        }
    });
    let joint = last.unwrap();
    let n = counts["Whole"] as f64;
    let fraction = matches["Whole"].1 as f64 / n;
    let starts = 513 - word.len() + 1;
    close(joint * fraction, 1.41639e-9, 1e-14);
    close(
        joint * (fraction * (1. - fraction) / n).sqrt(),
        4.22445e-10,
        1e-15,
    );
    close(joint * starts as f64, 3.11832e-5, 1e-10);
}
fn strokes() {
    let mut results = BTreeMap::new();
    let mut cases = BTreeMap::new();
    visit("strokes", |r| {
        let key = r.s("case");
        let id = (key.to_string(), r.u("seed"));
        assert!(cases.insert(id, [r.f("k_minus"), r.f("k_plus")]).is_none());
        assert!(r.f("error") < 1e-9);
        if key == "written" {
            return;
        }
        let (name, mode) = key.split_once('_').unwrap();
        let v = results.entry(name.to_owned()).or_insert([0_usize; 9]);
        let (a, b) = (r.i("hit_minus"), r.i("hit_plus"));
        let (x, y) = (r.f("k_minus"), r.f("k_plus"));
        if mode == "plain" {
            v[0] += 1;
            v[1] += usize::from(a > 0 || b > 0);
            v[2] += usize::from(x + y > 0.);
            v[3] += usize::from(x * y > 0.);
        } else {
            assert_eq!(mode, "selected");
            assert!(r.f("at_13_5") <= -1.5 && r.f("at_16_5") >= 1.5);
            v[4] += 1;
            let flags = [
                x * y > 0.,
                a < b,
                y > x,
                r.yes("clear_minus") && r.yes("clear_plus"),
            ];
            for i in 0..4 {
                v[5 + i] += usize::from(flags[..=i].iter().all(|x| *x));
            }
        }
    });
    visit("screen", |r| {
        let v = results[r.s("ensemble")];
        assert_eq!(v[0] + r.u("screened") + r.u("preload"), r.u("n"));
        assert_eq!(v[4] + r.u("excluded"), r.u("conditioned"));
        for (i, k) in [
            (1, "hit"),
            (2, "moved"),
            (3, "both"),
            (5, "paired"),
            (6, "ordered"),
            (7, "faster"),
            (8, "clear"),
        ] {
            assert_eq!(v[i], r.u(k));
        }
        assert_eq!(v[3], 0);
        assert!(v[8] > 0 && r.f("pair_prob") < 1e-7);
    });
    visit("copies", |r| {
        let e = r.f("remaining") + r.f("contact") + r.f("k_minus") + r.f("k_plus");
        near(e, 19.688329466566);
        if r.f("time") == 128. {
            let [x, y] = cases[&(r.s("case").to_string(), r.u("seed"))];
            near(x, r.f("k_minus"));
            near(y, r.f("k_plus"));
        }
    });
    visit("survey", |r| {
        assert_eq!(r.u("n"), 16384);
        assert!(r.u("now") <= r.u("any") && r.u("any") <= r.u("entries"));
        assert!(r.u("again") <= r.u("quiet") && r.u("quiet") <= r.u("any"));
        assert!(r.u("then") <= r.u("quiet_start"));
        assert!(r.u("l8") <= r.u("l32") && r.u("l32") <= r.u("l64") && r.u("l64") <= r.u("l128"));
        if r.s("sensor") == "load" {
            assert_eq!(r.u("any"), r.u("l128"));
        }
        if r.s("ensemble") == "Whole" {
            let mean = 2. * r.f("energy") / 464.;
            assert!((r.f("mean_square") / mean - 1.).abs() < 0.04);
        } else {
            assert_eq!(r.u("then"), r.u("any"));
        }
    });
}
pub fn check() {
    geometry();
    words();
    strokes();
    println!("Area integrals, 41 paired readings, warm blanks and conditional trials checked");
}
