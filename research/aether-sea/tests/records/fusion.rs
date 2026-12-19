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

#[test]
fn both_histories_have_an_effect_even_if_the_pair_stays_apart() {
    let mut records = data!("control");
    assert_eq!(records.len(), 495);
    records.extend(data!("refinement"));
    assert_eq!(records.len(), 693);
    for scale in ["48", "64", "128", "256", "512", "1024", "2048"] {
        let at = |code, branch, t, port| {
            find(
                &records,
                &[
                    ("size", scale),
                    ("code", code),
                    ("branch", branch),
                    ("t", t),
                    ("port", port),
                ],
            )
        };
        for side in ["a", "b"] {
            for code in ["00", "+0", "-0", "0+", "0-", "++", "--", "-+", "+-"] {
                let (start, stop) = (
                    at(code, "intact", "8.75", side),
                    at(code, "stop", "8.75", side),
                );
                for k in ["q", "early", "crest", "late"] {
                    assert_eq!(start[k], stop[k]);
                }
                assert!(n(start, "p") < -0.35 && n(stop, "p") == 0.);
                let end = at(code, "stop", "12", side);
                assert_eq!(
                    (end["frames"], end["singles"], end["pairs"]),
                    ("66", "0", "66")
                );
                let one = at(code, "intact", "10.65", "single");
                assert_eq!((one["zones"], one["peaks"]), ("1", "1"));
                let free = at(code, "intact", "12", side);
                assert!((12.0..=14.).contains(&n(free, "singles")));
                assert_eq!(free["zones"], "2");
            }
            for branch in ["intact", "stop"] {
                let [both, b, a, none] =
                    ["++", "-+", "+-", "--"].map(|c| n(at(c, branch, "12", side), "crest"));
                let limit = if branch == "stop" { 0.002 } else { 0.0007 };
                assert!(both - b > limit && both - a > limit);
                assert!(both - a - b + none > 0.00028);
            }
        }
    }
}

// Read the three bands back from the printed archive. This re-evaluation
// has no access to the integrator or to the simulator's Reader.
#[test]
fn a_common_calibration_can_give_the_same_answer_to_opposite_sides() {
    let training = data!("traces");
    let mut records = data!("control");
    records.extend(data!("refinement"));
    let bins = |r: &Row| ["early", "crest", "late"].map(|k| (n(r, k) * 1e5).round() as i64);
    let lib: Vec<_> = training.iter().map(|r| (bins(r), r)).collect();
    let mut scores = BTreeMap::new();
    for r in &records {
        let input = bins(r);
        let (best, matched) = lib
            .iter()
            .map(|(x, row)| {
                let dist = (0..3).map(|i| (x[i] - input[i]).pow(2)).sum::<i64>();
                (dist, row)
            })
            .min_by_key(|x| x.0)
            .unwrap();
        assert_eq!(best, r["squared_bins"].parse::<i64>().unwrap());
        assert_eq!(matched["code"], r["order"]);
        assert_eq!(matched["same_side"], r["same_side"]);
        assert_eq!(matched["other_side"], r["other_side"]);
        let bag = |s: &str| {
            let mut x = s.as_bytes().to_vec();
            x.sort();
            x
        };
        assert_eq!(bag(matched["code"]), bag(r["content"]));
        if r["branch"] == "intact" && r["t"] == "12" {
            let score = scores.entry(r["size"]).or_insert([0_usize; 3]);
            score[0] += 1;
            score[1] += usize::from(bag(r["code"]) == bag(r["content"]));
            score[2] += usize::from(r["code"] == r["order"]);
            if r["code"] == "+-" && r["size"] == "512" {
                assert_eq!((r["same_side"], r["other_side"]), ("-", "+"));
            }
        }
    }
    assert_eq!(scores["48"], [18, 18, 18]);
    assert_eq!(scores["64"], [18, 18, 18]);
    assert_eq!(scores["128"], [18, 2, 2]);
    assert_eq!(scores["256"], [18, 16, 10]);
    assert_eq!(scores["512"], [18, 16, 10]);
    assert_eq!(scores["1024"], [18, 18, 12]);
    assert_eq!(scores["2048"], [18, 18, 14]);
}
