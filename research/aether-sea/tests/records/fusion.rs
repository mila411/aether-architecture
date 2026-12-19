//! The replay and the article depend on these contrasts and denominators.
use super::{find, n, rows, Row};
use std::collections::BTreeMap;
macro_rules! data {
    ($file:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/fusion/",
            $file,
            ".csv"
        )))
    };
}

#[test]
fn single_maximum_is_something_more_than_a_connected_detector() {
    let runs = data!("scan");
    for code in ["00", "+-", "-+", "++", "--", "+0", "0+", "-0", "0-"] {
        let base = find(&runs, &[("case", "base"), ("code", code)]);
        assert!(n(base, "first_pair") < 7.5 && n(base, "bridge") > 8.5);
        assert!(n(base, "bridge") < n(base, "one_peak"));
        assert_eq!(base["one_peak"], base["one_eye"]);
        assert!(n(base, "one_records") >= 12. && n(base, "second_peak") < n(base, "second_pair"));
        assert_eq!(base["dim_extra"], base["raw_extra"]);
    }
    let bridge = find(
        &runs,
        &[("case", "damping"), ("code", "+-"), ("damping", "0.075")],
    );
    assert_eq!(n(bridge, "bridge"), 9.85);
    assert_eq!(bridge["one_peak"], "");
    for kind in ["instant", "delay", "pull"] {
        assert_eq!(
            find(&runs, &[("case", kind), ("code", "00")])["second_pair"],
            ""
        );
    }
    let course = data!("course");
    let grid = data!("grid");
    for (t, z, p) in [
        ("8.75", "2", "2"),
        ("10", "1", "2"),
        ("10.65", "1", "1"),
        ("11.25", "1", "2"),
        ("12", "2", "2"),
    ] {
        for code in ["+-", "-+", "00"] {
            let at = find(&course, &[("code", code), ("t", t)]);
            assert_eq!((at["zones"], at["peaks"]), (z, p));
            let mut last = f64::INFINITY;
            for cells in ["128", "256", "512"] {
                let r = find(&grid, &[("cells", cells), ("code", code), ("t", t)]);
                assert_eq!((r["zones"], r["peaks"]), (z, p));
                assert!(n(r, "mass_error") < 1e-12 && n(r, "low") >= 0.);
                if z == p {
                    let error = (n(r, "crest_a") - n(at, "crest_a")).abs();
                    assert!(error < last);
                    last = error;
                }
            }
        }
    }
}

#[test]
fn optical_order_and_the_even_part_have_distinct_carriers() {
    let cuts = data!("cuts");
    let sight = |code, cut, t, place| {
        find(
            &cuts,
            &[("code", code), ("cut", cut), ("t", t), ("place", place)],
        )
    };
    let reading = |cut| n(sight("+-", cut, "10.65", "fused"), "contrast");
    assert!(reading("intact") > 4e-4);
    assert_eq!(reading("intact"), reading("quiet_spring"));
    assert!((reading("intact") + reading("mirror")).abs() < 1e-10);
    for cut in ["even", "quiet_spectrum", "quiet_both"] {
        assert!(reading(cut).abs() < 1e-10);
        let a = n(sight("+-", cut, "12", "a"), "crest");
        let b = n(sight("+-", cut, "12", "b"), "crest");
        assert!((a - b).abs() < 1e-10);
    }
    let effects = data!("effects");
    for place in ["a", "b"] {
        let r = find(&effects, &[("t", "12"), ("port", place), ("band", "crest")]);
        for col in [
            "delta_a_given_plus",
            "delta_b_given_plus",
            "delta_a_given_minus",
            "delta_b_given_minus",
        ] {
            assert!(n(r, col).abs() > 0.0004);
        }
        assert!(n(r, "interaction").abs() > 0.0002 && n(r, "swap").abs() < 3e-5);
    }
    let checks = data!("check");
    for r in &checks {
        assert!(n(r, "low") >= -1e-8);
        if !r["beam_a"].is_empty() && r["code"] == "+-" {
            for k in ["beam_a", "beam_b"] {
                assert!(n(r, k) > 0.97);
            }
            for k in ["leak_a", "leak_b"] {
                assert!(n(r, k) < 0.0002);
            }
        }
    }
}

#[test]
fn both_accounts_balance_on_every_snapshot_but_disagree_about_crossing() {
    let records = data!("transport");
    let mut sums = BTreeMap::new();
    for r in &records {
        let entry = sums
            .entry((r["code"], r["t"], r["marked"]))
            .or_insert([0.; 5]);
        let mass = n(r, "total");
        assert!((mass - n(r, "from_a") - n(r, "from_b") - n(r, "outside")).abs() < 3e-12);
        assert!(n(r, "whole_error") < 1e-12);
        entry[0] += mass;
        for (i, k) in ["share_a", "share_b", "ordered_a", "ordered_b"]
            .iter()
            .enumerate()
        {
            assert!((-1e-9..=1. + 1e-9).contains(&n(r, k)));
            entry[i + 1] += mass * n(r, k);
        }
    }
    for ((code, t, marked), [total, a, b, ra, rb]) in sums {
        let dim = find(
            &records,
            &[
                ("code", code),
                ("t", t),
                ("marked", marked),
                ("place", "dim"),
            ],
        );
        for (v, w) in [
            (total, 1.),
            (a, ra),
            (b, rb),
            (a, n(dim, "parent_a")),
            (b, n(dim, "parent_b")),
        ] {
            assert!((v - w).abs() < 5e-12);
        }
    }
    let sample = |t, place| {
        find(
            &records,
            &[
                ("code", "+-"),
                ("t", t),
                ("marked", "7.25"),
                ("place", place),
            ],
        )
    };
    let a = sample("12", "a");
    assert!((n(a, "share_b") - 0.167251).abs() < 1e-6 && n(a, "ordered_b") == 0.);
    assert!(n(a, "ordered_a") > 0.999);
    assert!((n(sample("64", "a"), "share_a") - n(sample("64", "b"), "share_a")).abs() < 3e-5);
}

#[test]
fn changing_the_clock_helps_only_some_perturbations() {
    let scores = data!("scores");
    assert_eq!(data!("trials").len(), 2268);
    let counts = |case, t, fold, question| {
        let r = find(
            &scores,
            &[
                ("case", case),
                ("t", t),
                ("digits", "5"),
                ("fold", fold),
                ("question", question),
            ],
        );
        ["n", "correct", "unknown", "wrong"].map(|k| n(r, k) as usize)
    };
    assert_eq!(counts("refined", "10.65", "0", "ordered"), [9, 9, 0, 0]);
    assert_eq!(counts("calibration", "10.65", "1", "ordered"), [9, 3, 6, 0]);
    assert_eq!(counts("calibration", "16", "0", "ordered"), [9, 3, 6, 0]);
    assert_eq!(counts("onset", "12", "0", "content"), [72, 8, 0, 64]);
    assert_eq!(counts("damping", "12", "0", "content"), [72, 60, 0, 12]);
    assert_eq!(counts("timing", "12", "0", "content"), [72, 8, 0, 64]);
    for r in &scores {
        assert_eq!(n(r, "n"), n(r, "correct") + n(r, "wrong") + n(r, "unknown"));
    }
    let trigger = data!("trigger");
    let sorted = |r: &Row| {
        let mut v = r["code"].as_bytes().to_vec();
        v.sort();
        let mut w = r["content"].as_bytes().to_vec();
        w.sort();
        v == w
    };
    for (case, correct) in [("onset", 72), ("damping", 34), ("gain", 72)] {
        let selected: Vec<_> = trigger
            .iter()
            .filter(|r| r["case"] == case && r["digits"] == "5" && r["port"] != "single")
            .collect();
        assert_eq!(selected.len(), 72);
        assert_eq!(selected.iter().filter(|r| sorted(r)).count(), correct);
        assert!(selected
            .iter()
            .all(|r| n(r, "crest") == 3.5 && (11.68..11.72).contains(&n(r, "t"))));
    }
}

#[test]
fn identical_current_light_permits_three_distinct_immediate_futures() {
    let records = data!("futures");
    let episodes = data!("episodes");
    for order in ["48", "64"] {
        let at = |setting, t| {
            find(
                &records,
                &[
                    ("order", order),
                    ("code", "+-"),
                    ("setting", setting),
                    ("t", t),
                ],
            )
        };
        let first = at("intact", "10.65");
        for (setting, z, p) in [
            ("intact", "2", "2"),
            ("stop", "1", "2"),
            ("reverse", "1", "1"),
        ] {
            let now = at(setting, "10.65");
            for k in ["early0", "crest0", "late0", "q0"] {
                assert_eq!(first[k], now[k]);
            }
            let later = at(setting, "11.35");
            assert_eq!((later["zones"], later["visible_peaks"]), (z, p));
        }
        assert_eq!(n(first, "p0"), -n(at("reverse", "10.65"), "p0"));
        for (z, expected) in [
            ("0.025", 10),
            ("0.05", 4),
            ("0.055", 2),
            ("0.065", 1),
            ("0.07", 0),
        ] {
            let runs = episodes
                .iter()
                .filter(|r| r["order"] == order && r["code"] == "+-" && r["damping"] == z);
            assert_eq!(
                runs.clone().filter(|r| n(r, "samples") > 0.).count(),
                expected
            );
            assert!(
                runs.clone().count() > 0
                    && runs.clone().all(|r| n(r, "raw_one") <= n(r, "samples"))
            );
        }
    }
}
