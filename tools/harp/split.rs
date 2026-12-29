//! Reconstruct local decisions from the two stored samples per dial.
//! On the three calibration grids Duet also supplies every lit plane.
use super::table::{close, n, rows, x, Row};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const DIAL: [&str; 2] = ["compare", "level"];
const LOW: f64 = 0.36798;
const HIGH: f64 = 0.368016;
fn score(dose: f64, r: f64, spin: f64, level: bool) -> f64 {
    let scale = if level { 0.5 / dose.sqrt() } else { 1. };
    0.97065 + scale * (spin - 3. * r)
}
fn margin(z: f64) -> f64 {
    (z - LOW).min(HIGH - z)
}

fn budget(dose: f64, p: f64, r: f64, t: f64) {
    assert!(p >= -dose / 8. && r >= 0. && t >= 0.);
    // Absorbed energy follows independently from the net axial impulse.
    let energy = r * r + t * t + p * p / 16.;
    close(energy, dose * dose / 1024. + (dose + 8. * p), 2e-14);
    let price = energy - 8. * p;
    close(price / (0.5 + (0.25 + price / 1024.).sqrt()), dose, 2e-14);
}

fn samples(a: &Row<'_>, dose: f64) {
    let [p, r, t] = ["axial", "reference", "moving"].map(|k| x(a, k));
    budget(dose, p, r, t);
    let start = n(a, "split");
    assert_eq!(start > 0, t > 0.);
    let mut seen = BTreeMap::new();
    for k in ["energy_error", "dose_error", "momentum"] {
        assert!((0.0..8e-16).contains(&x(a, k)));
    }
    for k in ["balance", "work_error"] {
        assert!((0.0..1e-14).contains(&x(a, k)))
    }
    assert!(x(a, "unresolved") == 0. && x(a, "light") == 0.);
    for (i, name) in DIAL.iter().enumerate() {
        let j = i + 1;
        let f = |key: &str| x(a, &format!("{key}{j}"));
        let hit = n(a, name);
        let best = n(a, &format!("k{j}"));
        let allowed = |z: f64| (LOW..HIGH).contains(&z);
        for (k, [ax, q, v, power]) in [
            (best, ["p", "r", "t", "i"].map(f)),
            (hit, ["ax", "ref", "mov", "flux"].map(f)),
        ] {
            if k == 0 {
                assert!([ax, q, v, power].iter().all(|y| *y == 0.));
                continue;
            }
            assert!(
                start > 0
                    && start <= k
                    && k <= n(a, "cut")
                    && ax <= p + 1e-15
                    && v > 0.
                    && v <= t + 1e-15
            );
            assert!(power > 0. && power <= 1e-6 && q >= 0.32);
            close(q, r, 1e-15);
            budget(dose, ax, q, v);
            let obs = [ax, q, v, power];
            let existing = *seen.entry(k).or_insert(obs);
            for (left, right) in obs.into_iter().zip(existing) {
                close(left, right, 1e-15);
            }
            let z = score(dose, q, q.hypot(v), i == 1);
            let grade = margin(z);
            if k == best {
                close(grade, f("margin"), 4e-15);
                assert_eq!(allowed(z), hit != 0);
            }
            if k == hit {
                assert!(allowed(z) && hit <= best);
            }
        }
        assert_eq!(best == 0, start == 0);
        if best == 0 {
            assert!(hit == 0 && f("margin") == 0.);
        }
    }
    // An observation kept by one dial also constrains the other.
    for (k, [_, q, v, _]) in seen {
        for (i, name) in DIAL.iter().enumerate() {
            let z = score(dose, q, q.hypot(v), i == 1);
            assert!(margin(z) <= x(a, &format!("margin{}", i + 1)) + 4e-15);
            if (LOW..HIGH).contains(&z) {
                assert!((1..=k).contains(&n(a, name)));
            }
        }
    }
}

// Recover the reference spin from the last scalar sample before the
// clutch switches. No reconstruction of individual forces is necessary.
fn replay(a: &Row<'_>, planes: &[Row<'_>]) {
    let id = a["branch"];
    let m = n(a, "n");
    let mut frozen = None;
    let (mut previous, mut p) = (0., -0.25 / 8.);
    let mut hit = [0; 2];
    let mut best = [(0, f64::NEG_INFINITY); 2];
    let mut early = 0;
    for b in planes.iter().filter(|r| n(r, "n") == m) {
        let k = n(b, "k");
        let flux = x(b, &format!("{id}_power"));
        let total = x(b, id);
        p += flux / (8 * m) as f64;
        if early == 0 && flux > 0. && flux <= 1e-5 && (0.368..0.368021).contains(&total) {
            early = k;
        }
        if flux > 0. && flux <= 1e-6 && previous >= 0.32 {
            if frozen.is_none() {
                assert_eq!(n(a, "split"), k)
            }
            let reference = *frozen.get_or_insert(previous);
            for (i, key) in DIAL.iter().enumerate() {
                let z = score(0.25, reference, total, i == 1);
                if hit[i] == 0 && (LOW..HIGH).contains(&z) {
                    hit[i] = k;
                }
                if margin(z) > best[i].1 {
                    best[i] = (k, margin(z));
                }
                let f = |v: &str| x(a, &format!("{v}{}", i + 1));
                if n(a, key) == k {
                    close(f("ax"), p, 2e-15);
                    close(f("flux"), flux, 1e-16);
                }
                if n(a, &format!("k{}", i + 1)) == k {
                    close(f("p"), p, 2e-15);
                    close(f("i"), flux, 1e-16);
                }
            }
        }
        previous = total;
    }
    close(x(a, "axial"), p, 2e-15);
    close(x(a, "reference"), frozen.unwrap(), 2e-15);
    assert_eq!(n(a, "early"), early);
    for (i, key) in DIAL.iter().enumerate() {
        assert_eq!(
            [n(a, key), n(a, &format!("k{}", i + 1))],
            [hit[i], best[i].0]
        );
        close(x(a, &format!("margin{}", i + 1)), best[i].1, 4e-15);
    }
}

fn original(case: &Row<'_>, group: &[Row<'_>], duet: &Row<'_>, old: &[Row<'_>]) {
    for k in ["dose", "tap", "opening", "w1", "w2", "h1", "h2"] {
        close(x(case, k), x(duet, k), 5e-16);
    }
    for k in ["start1", "start2", "end1", "end2", "both", "lift"] {
        assert_eq!(n(case, k), n(duet, k));
    }
    assert_eq!(n(case, "fit"), n(duet, "install"));
    for (k, c) in ["disconnect", "replace"].into_iter().zip(&old[4..6]) {
        close(
            x(case, k),
            x(c, "peak_q").max(x(duet, &format!("amp_{k}"))),
            5e-15,
        );
    }
    for (a, b) in group.iter().zip(old) {
        assert_eq!(a["branch"], b["branch"]);
        for k in ["first", "release", "again", "cut", "reaction"] {
            assert_eq!(n(a, k), n(b, k));
        }
        assert_eq!(n(a, "changed"), n(b, "power_change"));
        assert_eq!(n(a, "primary"), n(b, "trip"));
        close(x(a, "reference").hypot(x(a, "moving")), x(b, "spin"), 3e-15);
        close(x(a, "light"), x(b, "light"), 1e-15);
    }
}

fn verify(case: &Row<'_>, group: &[Row<'_>]) -> [bool; 3] {
    let [live, bare, once, late] = group else {
        panic!("missing history")
    };
    let m = n(case, "n");
    for (a, id) in group.iter().zip(["live", "bare", "once", "late"]) {
        assert_eq!(
            (a["case"], n(a, "n"), a["branch"], n(a, "cut")),
            (case["case"], m, id, 48 * m)
        );
        samples(a, x(case, "dose"));
        close(x(a, "reference"), x(bare, "reference"), 2e-15);
        assert_eq!(n(a, "split"), n(bare, "split"));
        let [first, release, again, reaction, change] =
            ["first", "release", "again", "reaction", "changed"].map(|k| n(a, k));
        if id == "bare" {
            assert_eq!([first, release, again, reaction, change], [0; 5]);
        } else {
            assert!(first > 0 && first < release && release < 48 * m && reaction >= first);
            assert!(if id == "once" {
                again == 0
            } else {
                again > release && again <= 48 * m
            });
            if case["case"] == "narrow" {
                assert_eq!(change, 0);
            } else {
                assert!(change >= reaction + 3 * m && change <= 48 * m);
            }
        }
    }
    let first = n(live, "first");
    let lift = n(case, "lift");
    let fit = n(case, "fit");
    assert_eq!(
        [first, lift, lift],
        [n(once, "first"), n(once, "release"), n(live, "release")]
    );
    assert!(lift <= fit && fit < n(live, "again") && fit < n(late, "first"));
    let [a, b, c, d] = ["start1", "end1", "start2", "end2"].map(|k| n(case, k));
    let both = n(case, "drives") == 2
        && a < b
        && b < 6 * m
        && 6 * m < c
        && c < first
        && first <= d
        && d < 10 * m
        && ["w1", "w2", "h1", "h2"].iter().all(|k| x(case, k) > 0.)
        && ["disconnect", "replace"].iter().all(|k| x(case, k) < 0.024);
    let [compare, level] = DIAL.map(|id| {
        both && fit > 10 * m
            && group.iter().all(|r| x(r, "light") == 0.)
            && [live, once]
                .iter()
                .all(|r| n(r, "changed") > 0 && n(r, id) >= n(r, "changed"))
            && n(bare, id) == 0
            && n(late, id) == 0
    });
    let result = [both, compare, level];
    assert_eq!(
        ["both", "compare", "level"].map(|k| n(case, k)),
        result.map(usize::from)
    );
    result
}

pub(super) fn check(dir: &Path) {
    let files = ["split", "wheels", "duet", "duet_controls", "duet_light"]
        .map(|f| fs::read_to_string(dir.join(format!("{f}.csv"))).unwrap());
    let [cases, data, duet, controls, light] = files.each_ref().map(String::as_str);
    let duet = rows(duet, 113);
    let controls = rows(controls, 904);
    let light = rows(light, 508);
    let mut shared = 0;
    let mut keys = BTreeSet::new();
    let mut totals = [[0; 3]; 4];
    for (case, group) in rows(cases, 71).iter().zip(rows(data, 284).chunks_exact(4)) {
        let m = n(case, "n");
        let key = match case["case"] {
            "narrow" => "road1",
            k => k,
        };
        assert!(keys.insert((key, m)));
        if key == "base" {
            assert!((8..=256).contains(&m) && m % 8 == 0);
            close(x(case, "dose"), 0.25, 1e-16);
            close(x(case, "tap"), 0.25, 1e-16);
            close(x(case, "opening"), 0.23, 1e-16);
        } else {
            assert!([32, 64, 128].contains(&m));
        }
        if let Some(i) = duet.iter().position(|d| d["case"] == key && n(d, "n") == m) {
            original(case, group, &duet[i], &controls[8 * i..8 * i + 8]);
            shared += 1;
        } else {
            assert_eq!(key, "base");
        }
        if key == "base" && [32, 64, 128].contains(&m) {
            for a in group {
                replay(a, &light);
            }
        }
        let j = match key {
            "base" => 0,
            "road1" => 1,
            k if k.starts_with("dose") => 2,
            k if k.starts_with("tap") => 3,
            _ => unreachable!(),
        };
        let result = verify(case, group);
        let passed = key == "base" && m >= 32;
        assert_eq!(
            result,
            [true, passed, passed || matches!(key, "dose2" | "dose3")]
        );
        if key == "base" && m < 32 {
            for dial in DIAL {
                let answers = group
                    .iter()
                    .map(|r| usize::from(n(r, dial) > 0))
                    .collect::<Vec<_>>();
                assert_eq!(
                    answers,
                    [[0, 0, 0, 0], [0, 1, 1, 1], [1, 0, 1, 1]][m / 8 - 1]
                );
            }
        }
        for (z, b) in totals[j].iter_mut().zip(result) {
            *z += usize::from(b);
        }
    }
    assert_eq!(shared, 50);
    assert_eq!(totals, [[32, 29, 29], [3, 0, 0], [18, 0, 6], [18, 0, 0]]);
}
