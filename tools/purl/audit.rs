//! Recount observations and critical controls from the tables.
use super::{close, near, visit, Row};
use std::collections::{BTreeMap, BTreeSet};

fn classify(r: Row<'_>) -> &'static str {
    let fork = r.names.contains(&"fork");
    if r.i("first") < 0 {
        return "none";
    }
    if !fork && r.u("ties1") != 1 {
        return "tie1";
    }
    if r.i("second") < 0 {
        return "one";
    }
    if r.u(if fork { "ties" } else { "ties2" }) != 1 {
        return "tie2";
    }
    if r.u("initial") > 0 {
        return "initial";
    }
    let d = r.u("i").abs_diff(r.u("j"));
    if d.min(16 - d) < 3 {
        return "near";
    }
    if r.i("gap") < 0 {
        return "no_gap";
    }
    if r.f("floor") <= 0. {
        return "unresolved";
    }
    if r.u(if fork { "born" } else { "born2" }) <= r.u("gap") {
        return "early";
    }
    if !r.yes("gone") {
        return "present";
    }
    let (first, second) = if fork {
        ("side", "sign")
    } else {
        ("side1", "side2")
    };
    if r.i(first) == r.i(second) {
        "repeat"
    } else {
        "opposite"
    }
}
fn survey() {
    let mut strict = BTreeMap::new();
    let mut firsts = Vec::new();
    for (name, expected) in [
        ("warm", [94, 95, 47, 46, 6]),
        ("free", [79, 97, 0, 0, 0]),
        ("still", [82, 73, 18, 41, 15]),
    ] {
        let mut a = [0; 5];
        let mut n = 0;
        visit(name, |r| {
            let s = classify(r);
            assert_eq!(r.s("result"), s);
            assert_eq!(r.u("seed"), n);
            assert!(r.f("error") < 1e-6 && r.f("violation") < 1e-9);
            if name == "warm" {
                firsts.push((r.f("energy"), r.f("third"), r.u("initial")));
            } else {
                let (h, u, count) = firsts[n];
                near(h - u, r.f("energy") - r.f("third"));
                assert_eq!(count, r.u("initial"));
                if name == "free" {
                    near(u, r.f("third"));
                    assert_eq!((r.f("f1"), r.f("f2")), (0., 0.));
                } else {
                    assert_eq!(r.f("third"), 0.);
                }
            }
            if matches!(s, "repeat" | "opposite") {
                assert!(r.u("gap") >= r.u("first") + 9 && r.u("second") >= r.u("gap") + 17);
                if name == "warm" {
                    assert!(strict
                        .insert(n, (r.u("second"), r.u("gap"), r.u("j"), r.i("side2")))
                        .is_none());
                }
                if s == "repeat" {
                    a[0] += 1;
                    a[2] += usize::from(r.f("f1") > 0.);
                    a[3] += usize::from(r.f("f2") > 0.);
                    a[4] += usize::from(r.f("max1") < 0. && r.f("min2") > 0.);
                } else {
                    a[1] += 1;
                }
            }
            n += 1;
        });
        assert_eq!(a, expected);
    }
    let mut total = 0;
    visit("restart", |r| {
        let (t, g, i, side) = strict.remove(&r.u("seed")).unwrap();
        assert_eq!(r.u("gap"), g);
        assert_eq!(r.u("first") + g, t);
        assert_eq!((r.u("where_new"), r.i("sign")), (i, side));
        assert!(r.yes("identical"));
        assert_eq!(r.u("checks"), (1024 - g) * 4 + 1);
        assert_eq!(r.u("scalars"), 96 * r.u("checks"));
        total += r.u("scalars");
    });
    assert_eq!(total, 51_823_200);
    assert!(strict.is_empty());
}

fn reactions() {
    #[derive(Clone, Copy)]
    struct Outcome {
        open: i64,
        work: f64,
        remote: bool,
        anywhere: bool,
        repeat: Option<usize>,
    }
    for (name, expected) in [
        ("held", [1005, 511, 47, 55, 39, 43, 13, 13]),
        ("lost", [948, 439, 38, 42, 35, 30, 10, 10]),
    ] {
        let mut groups = BTreeMap::new();
        visit(name, |r| {
            assert!(r.f("s") < 0. && r.f("error") < 2e-6 && r.f("sums") < 1e-9);
            assert_eq!(r.s("result"), classify(r));
            let date = r.u("fork");
            assert_eq!(date > r.u("first"), name == "lost");
            assert_eq!(r.i("away") > 0, r.u("remote") > 0);
            assert_eq!(r.i("second") > 0, r.u("all") > 0);
            assert!(r.u("remote") <= r.u("all"));
            let w = r.f("into");
            assert!(w >= r.f("min") && w <= r.f("max"));
            let k = match r.s("arm") {
                "live" => 0,
                "off" => {
                    near(w, 0.);
                    1
                }
                "supply" => 2,
                _ => unreachable!(),
            };
            near(r.f("external"), if k == 2 { w } else { 0. });
            let v = groups
                .entry((r.u("seed"), date, r.u("i")))
                .or_insert([None; 3]);
            assert!(v[k]
                .replace(Outcome {
                    open: r.i("open"),
                    work: w,
                    remote: r.u("remote") > 0,
                    anywhere: r.u("all") > 0,
                    repeat: (classify(r) == "repeat").then(|| r.u("j")),
                })
                .is_none());
        });
        let mut total = [0; 8];
        for g in groups.values() {
            let abc = g.map(Option::unwrap);
            total[0] += 1;
            if abc[0].work <= 0.01 || abc.iter().any(|x| x.open < 0) {
                continue;
            }
            total[1] += 1;
            for key in [2, 4] {
                let [a, b, c] = abc.map(|x| if key == 2 { x.remote } else { x.anywhere });
                total[key] += usize::from(!a && b && c);
                total[key + 1] += usize::from(a && !b && !c);
            }
            let [a, b, c] = abc;
            total[6] += usize::from(!a.remote && b.repeat.is_some() && b.repeat == c.repeat);
            total[7] += usize::from(a.repeat.is_some() && !b.remote && !c.remote);
        }
        assert_eq!(total, expected);
    }
    visit("release", |r| {
        assert!(r.f("part_error") < 1e-5 && r.f("error") < 2e-6);
        match r.s("arm") {
            "supply" => near(r.f("into"), r.f("external")),
            "subtract" => near(r.f("external"), -r.f("emitted") - r.f("cross")),
            "reflect" | "live" | "off" => near(r.f("external"), 0.),
            _ => unreachable!(),
        }
        if matches!(r.s("arm"), "live" | "off" | "supply") && matches!(r.u("seed"), 18 | 69 | 306) {
            let yes = (r.s("arm") == "live") == (r.u("seed") == 18);
            assert_eq!(r.i("at") >= 0, yes);
            assert_eq!(r.i("any") >= 0, yes);
            if !yes {
                assert!(r.f("span") + 2. / r.f("rate") < 1.);
            }
        }
    });
}

fn histories() {
    let mut visits = BTreeSet::new();
    let mut seeds = BTreeSet::new();
    let mut repeat = BTreeSet::new();
    visit("twins", |r| {
        repeat.insert(r.u("seed"));
        assert!(r.yes("equal") && r.f("change") > 0.);
        if r.s("result") == "first" {
            assert_eq!(r.u("initial"), 0);
            assert_eq!(r.u("second"), r.u("visit"));
            assert_eq!(r.u("visit_site"), r.u("j"));
            assert_eq!(r.i("visit_side"), r.i("side"));
            visits.insert((r.u("seed"), r.s("swap").to_string()));
            seeds.insert(r.u("seed"));
            assert!(!r.yes("clear"));
        }
    });
    assert_eq!((repeat.len(), seeds.len(), visits.len()), (94, 58, 97));
    let mut missed = [0; 2];
    let mut same = visits.clone();
    visit("lives", |r| {
        let k = (r.u("seed"), r.s("swap").to_string());
        assert!(visits.contains(&k));
        assert_eq!(r.s("a"), "repeat");
        assert_eq!(r.s("b"), "first");
        let miss = r.i("at_b") != r.i("first_b");
        match r.u("rate") {
            64 => missed[0] += usize::from(miss),
            128 => {
                missed[1] += usize::from(miss);
                assert!(same.remove(&k));
            }
            256 | 512 => assert_eq!(miss, r.u("seed") == 25),
            _ => unreachable!(),
        }
    });
    assert_eq!(missed, [6, 7]);
    assert!(same.is_empty());
    visit("distance", |r| {
        assert_eq!(r.u("radius"), (7 * 3 + 8 * 2) * 6 * r.u("rate"));
        assert_eq!(r.yes("separated"), r.u("n") / 2 > r.u("radius") + 2);
        assert_eq!(r.u("same"), 6 * r.u("rate") + 1);
        assert!(r.f("remote") > 0. && r.f("gap") > 0.);
        assert_eq!(r.u("other"), 0);
        if r.s("arm") == "early" {
            assert!(r.u("early") > 0 && r.u("old_last") < r.u("birth"));
            assert_eq!(r.i("old_side"), r.i("side"));
        } else {
            assert_eq!(r.u("early"), 0);
            assert!(r.f("before") > 0.);
        }
    });
    visit("unheard", |r| assert!(r.yes("equal")));
}
fn direction(r: Row<'_>) -> &'static str {
    if r.i("b") < 0 {
        "none"
    } else if r.u("ties") != 1 {
        "tie"
    } else if r.u("site") != r.u("j") {
        "site"
    } else if r.i("mark") != r.i("side") {
        "side"
    } else if r.f("force_b") == 0. {
        "mixed"
    } else if r.f("force_a") * r.f("force_b") > 0. {
        "same"
    } else if r.f("force_a") > 0. {
        "out"
    } else {
        "in"
    }
}
fn outcomes() {
    let mut best = BTreeMap::new();
    let mut hit = [0, 0, 0];
    visit("turns", |r| {
        let d = direction(r);
        assert_eq!(r.s("result"), d);
        if matches!(d, "out" | "in") {
            hit[usize::from(d == "in")] += 1;
            let score = r.f("force_a").abs().min(r.f("force_b").abs());
            let item = best
                .entry((r.u("seed"), d == "out"))
                .or_insert((0., String::new(), 0));
            if item.0 < score {
                *item = (score, r.s("mode").to_owned(), r.u("k"));
            }
        } else if d == "same" {
            hit[2] += 1;
        }
    });
    assert_eq!(hit, [10, 9, 35]);
    assert_eq!(best.len(), 12);
    for (seed, positive, mode, k) in [
        (915, true, "axial", 6),
        (18, true, "axial", 28),
        (514, true, "axial", 5),
        (976, true, "axial", 13),
        (140, true, "axial", 1),
        (677, true, "light", 29),
        (1118, false, "third", 6),
        (1815, false, "light", 14),
        (91, false, "light", 19),
        (898, false, "axial", 19),
        (1015, false, "axial", 26),
        (80, false, "axial", 1),
    ] {
        let q = &best[&(seed, positive)];
        assert_eq!((&q.1[..], q.2), (mode, k));
    }
    for group in ["reserved", "narrow", "neighbourhood"] {
        let mut totals = BTreeMap::new();
        let mut pass = BTreeMap::new();
        visit(group, |r| {
            let hit = matches!(r.s("result"), "in" | "out");
            let dense = hit && r.yes("pass_a") && r.yes("pass_b");
            let whole = dense
                && r.yes("clean_a")
                && r.yes("clean_b")
                && r.i("closed_a") >= 0
                && r.i("closed_b") >= 0;
            assert_eq!((dense, whole), (r.yes("dense"), r.yes("whole")));
            if hit {
                assert_eq!(r.s("a"), "repeat");
                assert!(r.f("fa") * r.f("dir") > 0. && r.f("fb") * r.f("dir") < 0.);
            }
            if dense {
                assert!(r.f("margin_a") > 0. && r.f("margin_b") > 0.);
                assert!(r.f("impulse_a") * r.f("dir") > 0. && r.f("impulse_b") * r.f("dir") < 0.);
            }
            let rate = r.u("rate");
            let bits = r.u("bits");
            let total = totals.entry((bits, rate)).or_insert([0; 4]);
            total[0] += 1;
            total[1] += usize::from(hit);
            total[2] += usize::from(dense);
            total[3] += usize::from(whole);
            if group == "reserved" && whole {
                assert!(matches!(
                    (r.u("design"), r.u("seed")),
                    (1118, 0) | (514, 49214)
                ));
            }
            if group == "narrow" {
                assert_eq!(
                    whole,
                    r.u("design") == 1118 || (r.u("design") == 514 && rate < 256)
                );
                if r.u("design") == 514 && rate >= 256 {
                    assert!(r.u("first_a") < 14 * rate);
                }
            }
            if group == "neighbourhood" {
                assert!(pass
                    .entry((r.u("divisor"), rate))
                    .or_insert_with(BTreeMap::new)
                    .insert(r.u("seed"), whole)
                    .is_none());
            }
        });
        if group == "reserved" {
            for rate in [64, 128, 256, 512] {
                assert_eq!(totals[&(0, rate)], [12, 12, 11, 1]);
            }
            assert_eq!(totals[&(24, 64)], [768, 419, 407, 1]);
            assert_eq!(totals[&(16, 64)], [768, 71, 70, 0]);
            for bits in [8, 4] {
                assert_eq!(totals[&(bits, 64)], [768, 0, 0, 0]);
            }
        }
        if group == "neighbourhood" {
            for (d, n) in [
                (1, 0),
                (4, 0),
                (16, 0),
                (64, 3),
                (256, 19),
                (1024, 32),
                (4096, 32),
            ] {
                let a = &pass[&(d, 128)];
                assert_eq!(a.len(), 32);
                assert_eq!(a, &pass[&(d, 512)]);
                assert_eq!(a.values().filter(|&&v| v).count(), n);
                for (key, &ok) in &pass[&(d, 2048)] {
                    assert_eq!(a[key], ok);
                }
            }
        }
    }
}
fn local() {
    let mut values = BTreeMap::new();
    visit("local", |r| {
        let raw = values
            .entry((r.s("case").to_string(), r.s("role").to_string()))
            .or_insert([f64::NAN; 15]);
        raw[r.u("n")] = r.f("value");
        if r.u("n") == 14 {
            let shear = (raw[14] - raw[8]) / 2f64.sqrt();
            let d = (-2. - raw[0] - raw[3]).max(0.);
            let f = -16. * d.powi(7) / (1. + d * d).powi(5) * shear;
            near(r.f("force"), f);
            close(r.f("power"), -f * (raw[12] - raw[6]) / 4., 1e-9);
        }
    });
    let t = |s: &str| values[&("triple".to_owned(), s.to_string())];
    assert_eq!(t("return").map(f64::to_bits), t("twin").map(f64::to_bits));
    assert_ne!(t("first"), t("return"));
    for (a, b) in t("return").into_iter().zip(t("replay")) {
        close(a, b, 1e-8);
    }
    visit("exits", |r| {
        assert!(r.f("error") < 1e-6);
        if r.s("arm") == "live" {
            assert_ne!(r.i("held"), 0);
        } else if r.s("arm") == "supply" {
            near(r.f("into"), r.f("external"));
        } else {
            near(r.f("into"), 0.);
        }
    });
}
pub fn check() {
    survey();
    reactions();
    histories();
    outcomes();
    local();
    println!("Survey, recoil, matching pasts, the two deadlines and all design criteria verified");
}
