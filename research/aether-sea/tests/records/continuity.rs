//! Regression checks for the recorded physical and optical statements.
use super::{find, n, rows, Row};

macro_rules! data {
    ($file:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/continuity/",
            $file,
            ".csv"
        )))
    };
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 5e-11, "{a} vs {b}");
}

#[test]
fn birth_division_and_a_dark_interval_depend_on_sensitivity() {
    let r = data!("bare");
    let at = |time, floor| find(&r, &[("history", "quiet"), ("t", time), ("floor", floor)]);
    assert_eq!(at("5", "2.5")["arcs"], "1");
    let mixed = at("5.35", "2.5");
    assert_eq!(
        (mixed["arcs"], mixed["peaks"], mixed["contrast_a"]),
        ("1", "2", "")
    );
    assert_eq!(at("5.35", "2.7")["arcs"], "0");
    assert_eq!(at("6", "2.7")["arcs"], "2");
    assert!(r
        .iter()
        .filter(|x| x["floor"] == "2.9")
        .all(|x| x["arcs"] != "1"));
    let mist = data!("mist");
    assert_eq!(mist.len(), 64);
    for x in &mist {
        assert!(n(x, "initial_max") < 1.2);
        let first = x["first"] == "true";
        let instant = x["law"] == "instant";
        assert_eq!(!x["birth"].is_empty(), first && instant);
        assert_eq!(x["final_eyes"] == "2", first || !instant);
        if first && instant {
            assert_eq!(x["dark"], "0");
            assert!(n(x, "mixed") > 0.);
        }
    }
    let life = data!("life");
    let row = |t| find(&life, &[("t", t)]);
    assert_eq!(row("0")["eyes"], "0");
    assert_eq!(row("8.75")["eyes"], "1");
    assert_eq!((row("10")["arcs"], row("10")["peaks"]), ("1", "2"));
    assert_eq!(row("32")["eyes"], "2");
    let laws = data!("conditions");
    let case = |name| find(&laws, &[("case", name)]);
    assert_eq!(case("flat")["birth"], "");
    assert_eq!(case("no_second")["end_eyes"], "1");
    close(n(case("free"), "split"), 10.45);
    assert_eq!(case("stationary")["split"], case("free")["split"]);
}

#[test]
fn one_late_record_can_have_two_incompatible_pasts() {
    let r = data!("lineage");
    assert!(r
        .iter()
        .all(|x| x["pair_arcs"] == "2" && x["pair_peaks"] == "2"));
    assert!(r
        .iter()
        .any(|x| x["fork_arcs"] == "1" && x["fork_peaks"] == "1"));
    for (label, last) in [("same_3", 9.), ("same_5", 11.15), ("same_7", 13.)] {
        close(
            r.iter()
                .filter(|x| x[label] == "false")
                .map(|x| n(x, "t"))
                .fold(0., f64::max),
            last,
        );
    }
    for row in &r {
        if n(row, "t") >= 11.2 {
            assert_eq!(row["same_5"], "true");
        }
        if row["port"] == "unresolved" {
            assert_eq!(row["delta"], "");
            continue;
        }
        for channel in ["early", "crest", "late"] {
            let x = n(row, &format!("fork_{channel}"));
            let y = n(row, &format!("pair_{channel}"));
            assert!((x - y).abs() < n(row, "delta") + 2e-10);
        }
    }
    let profiles = data!("profiles");
    for row in profiles.iter().filter(|x| !x["case"].starts_with("old_")) {
        close(n(row, "p0"), n(row, "p128"));
        let integral = (0..128).map(|i| n(row, &format!("p{i}"))).sum::<f64>() / 128.;
        assert!((integral - 1.).abs() < 1e-7);
    }
}

#[test]
fn the_accounting_conventions_agree_on_totals_and_disagree_on_provenance() {
    for r in data!("flow") {
        let m = |key| n(&r, key);
        for (x, y, d) in [
            ("old_a", "old_b", "old_dim"),
            ("ordered_a", "ordered_b", "ordered_dim"),
        ] {
            close(m(x) + m(y) + m(d), m("parent"));
            assert!(m(x) >= 0. && m(x) <= m("mass_a") + 1e-10);
            assert!(m(y) >= 0. && m(y) <= m("mass_b") + 1e-10);
        }
        close(m("fate_a") + m("fate_b") + m("fate_dim"), 1.);
        close(m("old_b") / m("mass_b"), m("origin_b"));
        close(m("old_a") / m("parent"), m("fate_a"));
        close(m("whole_error"), 0.);
        if r["history"] == "forward" && r["t"] == "12" {
            close(m("origin_a"), 0.834590609379);
            close(m("origin_b"), 0.741444064987);
            close(m("mass_a"), m("ordered_a"));
        }
    }
    let exchange = data!("exchange");
    for group in exchange.chunks_exact(3) {
        for r in group {
            close(
                n(r, "to_a") + n(r, "to_b") + n(r, "to_dim"),
                n(r, "source_mass"),
            );
            close(
                n(r, "ordered_a") + n(r, "ordered_b") + n(r, "ordered_dim"),
                n(r, "source_mass"),
            );
        }
        for (x, y) in [
            ("mass_a", "to_a"),
            ("mass_b", "to_b"),
            ("mass_a", "ordered_a"),
            ("mass_b", "ordered_b"),
        ] {
            close(n(&group[0], x), group.iter().map(|r| n(r, y)).sum());
        }
    }
    let late = find(
        &exchange,
        &[("history", "quiet"), ("source", "a"), ("t", "160")],
    );
    close(n(late, "ordered_b"), 0.);
    assert!(n(late, "fraction_b") > 0.274);
    assert!((n(late, "fraction_a") - n(late, "fraction_b")).abs() < 1e-8);
}

#[test]
fn a_weak_residual_changes_sign_with_timing_and_radiative_weighting() {
    let sight = data!("sight");
    let view = |t, port| find(&sight, &[("history", "forward"), ("t", t), ("port", port)]);
    assert_eq!(view("8.75", "single")["reading"], "1");
    assert_eq!(view("12", "a")["reading"], "1");
    assert_eq!(view("12", "b")["reading"], "-1");
    assert_eq!(view("12", "b")["joint_reading"], "1");
    assert_eq!(view("13", "b")["joint_reading"], "0");
    let radiation = data!("radiation");
    for t in ["8.75", "11", "12", "13"] {
        let flux = |panels| {
            n(
                find(
                    &radiation,
                    &[
                        ("history", "forward"),
                        ("t", t),
                        ("floor", "2.7"),
                        ("panels", panels),
                    ],
                ),
                "ambient",
            )
        };
        assert!((flux("128") - flux("512")).abs() < 2e-8);
        assert_eq!(flux("512") > 0., matches!(t, "8.75" | "11"));
    }
    let timing = data!("timing");
    let delayed = |h, da, db| {
        find(
            &timing,
            &[
                ("history", h),
                ("t", "12"),
                ("offset_a", da),
                ("offset_b", db),
            ],
        )["reading"]
    };
    assert_eq!(delayed("quiet", "0", "0"), "0");
    assert_eq!(delayed("quiet", "0", "0.025"), "1");
    assert_eq!(delayed("forward", "0.025", "0"), "-1");
    let cuts = data!("cuts");
    let intervention = |c| find(&cuts, &[("history", "forward"), ("t", "12"), ("cut", c)]);
    assert_eq!(intervention("spectrum")["reading"], "1");
    assert_eq!(intervention("strain")["reading"], "0");
    assert_eq!(intervention("uniform")["arcs"], "0");
    let control = |h, c| {
        n(
            find(&cuts, &[("history", h), ("cut", c), ("t", "20")]),
            "crest_a",
        )
    };
    close(control("focus", "restart"), control("spread", "restart"));
    assert!(control("focus", "reseed") - control("spread", "reseed") > 0.0005);
}

#[test]
fn the_second_solver_and_finer_truncations_resolve_the_residual() {
    let limits = data!("limits");
    let base = find(&limits, &[("case", "reference")]);
    assert!(n(find(&limits, &[("order", "16")]), "min") < -1e-4);
    for r in limits.iter().filter(|r| n(r, "order") >= 40.) {
        assert!(n(r, "min") >= 0.);
        assert!((n(r, "joint") - n(base, "joint")).abs() < 1e-11);
        assert!((n(r, "old_a") - n(base, "old_a")).abs() < 1e-8);
    }
    let grid = data!("volume");
    for r in &grid {
        assert!(n(r, "min") >= 0. && n(r, "mass_error") < 1e-12);
    }
    let select = |name, h, t| {
        find(
            &grid,
            &[
                ("response", name),
                ("history", h),
                ("t", t),
                ("cells", "512"),
            ],
        )
    };
    let signal = n(select("delayed", "forward", "12"), "joint");
    assert!((signal / n(base, "joint") - 1.).abs() < 0.01);
    for c in ["wing_early", "wing_late", "crest_high"] {
        let gap = |t| (n(select("fork", "quiet", t), c) - n(select("pair", "quiet", t), c)).abs();
        assert!(gap("8") > 1e-5 && gap("16") < 1e-9);
    }
}

fn check_scores(group: &[&Row], s: &Row) {
    let mut total = [0usize; 7];
    let decide = |x: f64| {
        if x.abs() <= n(s, "floor") {
            0
        } else if x > 0. {
            1
        } else {
            -1
        }
    };
    for (i, t) in group.iter().enumerate() {
        let truth = n(t, "truth") as i8;
        let mut add = |y| match (truth, y) {
            (0, 0) => total[4] += 1,
            (0, _) => {
                total[4] += 1;
                total[5] += 1;
            }
            (_, 0) => total[2] += 1,
            _ if truth == y => total[0] += 1,
            _ => total[1] += 1,
        };
        match s["method"] {
            "joint" => add(decide(n(t, "joint"))),
            "parent" => add(decide(n(t, "parent"))),
            "single" => {
                add(decide(n(t, "contrast_a")));
                add(decide(n(t, "contrast_b")));
            }
            "template" => {
                add(n(t, "template_a") as i8);
                add(n(t, "template_b") as i8);
            }
            "mismatched" => {
                let peer = group[(i + 3) % group.len()];
                assert_eq!(peer["truth"], t["truth"]);
                assert_ne!(peer["seed"], t["seed"]);
                add(decide(-0.5 * (n(t, "contrast_a") + n(peer, "contrast_b"))));
            }
            _ => panic!("unknown rule"),
        }
    }
    for (key, v) in [
        "correct",
        "wrong",
        "unresolved",
        "missing",
        "quiet",
        "false_positive",
        "missing_quiet",
    ]
    .iter()
    .zip(total)
    {
        assert_eq!(n(s, key), v as f64, "{key} in {s:?}");
    }
}

#[test]
fn recount_the_held_out_histories_including_silent_controls() {
    let blind = data!("blind");
    assert_eq!(blind.len(), 960);
    for x in &blind {
        assert_eq!(n(x, "seed") > 8., x["set"] == "test");
        let wing = |a, b| (n(x, b) - n(x, a)) / (n(x, b) + n(x, a));
        let a = wing("early_a", "late_a");
        let b = wing("early_b", "late_b");
        close(a, n(x, "contrast_a"));
        close(b, n(x, "contrast_b"));
        close(-(a + b) * 0.5, n(x, "joint"));
    }
    let scores = data!("scores");
    assert_eq!(scores.len(), 104);
    for s in &scores {
        let group = blind
            .iter()
            .filter(|x| x["set"] == "test" && x["scene"] == s["scene"] && x["age"] == s["age"])
            .collect::<Vec<_>>();
        assert_eq!(group.len(), 96);
        check_scores(&group, s);
    }
    let count = |scene, age, method| {
        find(
            &scores,
            &[
                ("scene", scene),
                ("age", age),
                ("method", method),
                ("floor", "0.00001"),
            ],
        )
    };
    assert_eq!(count("clear", "11", "joint")["correct"], "64");
    assert_eq!(count("clear", "12", "joint")["correct"], "34");
    assert_eq!(count("clear", "13", "joint")["unresolved"], "64");
    assert_eq!(count("late", "11", "joint")["false_positive"], "10");
}

#[test]
fn the_emitting_core_and_its_dark_surroundings_bias_the_read_in_opposite_directions() {
    let spectral = data!("location");
    let cells = data!("local_grid");
    assert_eq!((spectral.len(), cells.len()), (630, 63));
    for row in spectral.iter().chain(&cells) {
        assert!(n(row, "min_at_cut") > 0.1);
        if row.contains_key("cells") {
            assert_eq!(n(row, "leak_max"), 0.);
            assert!(n(row, "mass_error") < 1e-12);
        }
        if row["t"] != "6.5" {
            continue;
        }
        let sign = match row["history"] {
            "quiet" => 0.,
            "forward" => 1.,
            "reverse" => -1.,
            _ => unreachable!(),
        };
        match row["kept"] {
            // Recentering before the mask shifts the 128-cell signal
            // below the detector floor even if we keep the whole field.
            "intact" if row.get("cells") == Some(&"128") => {
                assert_eq!(n(row, "reading"), 0.);
                if sign != 0. {
                    assert!((5e-6..6e-6).contains(&(sign * n(row, "joint"))));
                }
            }
            "core" | "intact" | "edge" => assert_eq!(n(row, "reading"), sign),
            "dim" => assert_eq!(n(row, "reading"), -sign),
            "even" => assert_eq!(n(row, "reading"), 0.),
            _ => {}
        }
    }
    let sample = |name| {
        find(
            &spectral,
            &[
                ("t", "6.5"),
                ("history", "forward"),
                ("order", "48"),
                ("kept", name),
            ],
        )
    };
    close(
        ["core", "dim", "edge"]
            .iter()
            .map(|s| n(sample(s), "odd_share"))
            .sum(),
        1.,
    );
    for mask in ["core", "dim", "edge"] {
        let independent = find(
            &cells,
            &[("history", "forward"), ("cells", "512"), ("kept", mask)],
        );
        assert!((n(independent, "joint") / n(sample(mask), "joint") - 1.).abs() < 0.01);
    }
}

#[test]
fn unforced_earlier_light_can_be_recalled_denied_or_invented() {
    let r = data!("inherit");
    assert_eq!(r.len(), 32 * 6 * 2);
    let vote = |x: f64| {
        if x > 1e-5 {
            1.
        } else if x < -1e-5 {
            -1.
        } else {
            0.
        }
    };
    for row in &r {
        let contrast = |side: &str| {
            let a = n(row, &format!("early_{side}"));
            let b = n(row, &format!("late_{side}"));
            assert!(a >= 0. && b >= 0.);
            (b - a) / (b + a)
        };
        let (p, a, b) = (contrast("parent"), contrast("a"), contrast("b"));
        assert!(a * b < 0.);
        let recall = |c: f64| n(row, "reference").copysign(c) - c;
        close(n(row, "c_parent"), p);
        close(n(row, "c_a"), a);
        close(n(row, "c_b"), b);
        for (x, key, label) in [
            (p, "c_parent", "target"),
            (recall(a), "signal_a", "read_a"),
            (recall(b), "signal_b", "read_b"),
            (-(a + b) * 0.5, "joint", "read_joint"),
        ] {
            close(n(row, key), x);
            assert_eq!(n(row, label), vote(x));
        }
        assert!(n(row, "t_parent") < n(row, "t_a").min(n(row, "t_b")));
        if row["world"] == "free" {
            let counterpart = |world| {
                find(
                    &r,
                    &[
                        ("world", world),
                        ("seed", row["seed"]),
                        ("level", row["level"]),
                    ],
                )
            };
            let rev = counterpart("mirror");
            let fine = counterpart("fine");
            for (u, v) in [
                ("c_parent", "c_parent"),
                ("signal_a", "signal_b"),
                ("signal_b", "signal_a"),
                ("joint", "joint"),
            ] {
                close(n(row, u), -n(rev, v));
                assert!((n(row, u) - n(fine, u)).abs() < 2e-9);
            }
            for key in ["target", "read_a", "read_b", "read_joint"] {
                assert_eq!(row[key], fine[key]);
            }
        }
    }
    let group = |world: &str, level: &str| {
        r.iter()
            .filter(|x| x["world"] == world && x["level"] == level)
            .collect::<Vec<_>>()
    };
    // Only parents with a resolved spontaneous sign belong in the
    // denominator. Do not count the mirror worlds as new samples.
    let mut cases = [0; 4];
    let mut joint = [0; 3];
    for row in group("free", "3.2") {
        let sign = n(row, "target");
        if sign == 0. {
            continue;
        }
        let score = |key: &str| n(row, key) * sign;
        let (a, b) = (score("read_a"), score("read_b"));
        let index = if a == 1. && b == 1. {
            0
        } else if a * b < 0. {
            1
        } else if a + b == 1. {
            2
        } else {
            assert_eq!(a + b, -1.);
            3
        };
        cases[index] += 1;
        joint[(score("read_joint") + 1.) as usize] += 1;
    }
    assert_eq!(cases, [11, 7, 12, 1]);
    assert_eq!(joint, [0, 7, 24]);
    for x in group("free", "3.6") {
        assert!(["read_a", "read_b", "read_joint"]
            .iter()
            .all(|&key| x[key] == "0"));
    }
    for (world, level, expected) in [
        ("even", "3.2", 44),
        ("varied_even", "3.2", 62),
        ("even", "3.6", 0),
        ("varied_even", "3.6", 64),
    ] {
        let mut invented = 0;
        for x in group(world, level) {
            close(n(x, "c_parent"), 0.);
            assert_eq!(x["read_joint"], "0");
            invented += usize::from(x["read_a"] != "0") + usize::from(x["read_b"] != "0");
        }
        assert_eq!(invented, expected);
    }
}

#[test]
fn the_shape_recovers_after_partial_mixing_but_not_perfect_erasure() {
    let r = data!("shape");
    let at = |case, t| find(&r, &[("case", case), ("t", t)]);
    let event = |case, sample| find(&r, &[("case", case), ("sample", sample)]);
    for row in &r {
        assert!(n(row, "odd") < 1e-10);
        close(n(row, "slope"), -n(row, "first") - 2. * n(row, "second"));
    }
    for case in ["instant", "fine", "delayed"] {
        let v = event(case, "slope");
        let u = event(case, "curvature");
        assert!(n(v, "slope") > 0. && n(v, "curvature") < 0.);
        assert!(n(u, "curvature") > 0. && n(u, "max") > n(u, "centre"));
        assert!(n(u, "t") > n(v, "t"));
        assert!(n(v, "profile_error") > 0.5);
    }
    close(n(event("instant", "curvature"), "t"), 5.29);
    close(n(event("fine", "curvature"), "t"), 5.2875);
    assert!(r
        .iter()
        .filter(|x| x["case"] == "single")
        .all(|x| n(x, "curvature") < 0. && n(x, "offset") == 0.));
    let prior = event("wash", "before");
    let after = event("wash", "after");
    close(n(after, "max"), 1. + 0.01 * (n(prior, "max") - 1.));
    assert!(n(after, "curvature") > 0. && n(at("wash", "13"), "curvature") < 0.);
    assert!(n(at("wash", "17"), "curvature") < 0. && n(at("wash", "18"), "curvature") > 0.);
    close(n(at("flat", "96"), "max"), 1.);
    for case in ["instant", "fine", "wash"] {
        let x = at(case, "96");
        let theta = (-n(x, "first") / (2. * n(x, "second"))).acos();
        close(n(x, "stationary_offset"), theta);
        assert!((n(x, "offset") - theta).abs() < std::f64::consts::PI / 2048.);
        assert!(n(x, "drift") > 0.8 && n(x, "current") < 1e-11 && n(x, "profile_error") < 1e-11);
        close(n(x, "max"), n(at("instant", "96"), "max"));
    }
}
