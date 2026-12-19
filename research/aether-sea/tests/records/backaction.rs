//! Audit the published events, payments and conditional contrasts.
//! The process and medium tests separately run the optical reader and solver.
use super::{find, n, rows, Row};
use std::collections::{BTreeMap, BTreeSet};

macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/backaction/",
            $name,
            ".csv"
        )))
    };
}

fn balance(r: &Row) {
    for key in ["err_activity", "err_light", "err_spring"] {
        assert!(n(r, key).abs() < 2e-11, "{key} {r:?}");
    }
}

#[test]
fn the_budget_is_physical_even_when_the_record_is_discarded() {
    let matrix = table!("matrix");
    assert_eq!(matrix.len(), 837);
    let mut keys = BTreeSet::new();
    let mut blind = 0;
    for r in &matrix {
        let key = ["law", "code", "branch", "side", "dose", "action"].map(|k| r[k]);
        assert!(keys.insert(key));
        assert_eq!([r["first"], r["second"], r["ready"]], ["2", "2", "1"]);
        balance(r);
        assert!((n(r, "activity") - 1.).abs() < 3e-12);
        assert!((n(r, "stored") + n(r, "light") - 1.).abs() < 3e-12);
        assert!((n(r, "taken") - n(r, "emitted") - n(r, "stored")).abs() < 3e-12);
        assert!((n(r, "spring") - n(r, "work") + n(r, "heat") + n(r, "removed")).abs() < 3e-12);
        if r["action"] == "blind" {
            let once = find(
                &matrix,
                &[
                    ("law", r["law"]),
                    ("code", r["code"]),
                    ("branch", r["branch"]),
                    ("side", r["side"]),
                    ("dose", r["dose"]),
                    ("action", "once"),
                ],
            );
            assert!(r.iter().all(|(&k, &v)| k == "action" || once[k] == v));
            blind += 1;
        }
        if r["law"] == "fast" && r["branch"] == "free" && r["action"] == "once" {
            assert!(!r["a_one"].is_empty());
        }
    }
    assert_eq!(blind, 27);
}

#[test]
fn delay_and_dose_can_change_the_sign_of_the_result() {
    let long = table!("long");
    let mut cases = 0;
    for speed in ["wave", "fast"] {
        for (rule, dose) in [
            ("once", "0"),
            ("once", "0.25"),
            ("train", "0.5"),
            ("bright", "0.5"),
        ] {
            let mut codes = BTreeSet::new();
            for r in long
                .iter()
                .filter(|r| r["law"] == speed && r["action"] == rule && r["dose"] == dose)
            {
                assert!(codes.insert(r["code"]));
                assert_eq!(r["end"], "64");
                balance(r);
                let reunion = speed == "fast" || dose != "0";
                let redivision = reunion && rule != "train";
                assert_eq!(!r["a_one"].is_empty(), reunion);
                assert_eq!(!r["a_two"].is_empty(), redivision);
                assert_eq!(!r["a_multi"].is_empty(), redivision);
                assert_eq!(
                    !r["e_two"].is_empty(),
                    redivision && !(rule == "bright" && speed == "fast")
                );
                if redivision {
                    assert!(n(r, "a_one") < n(r, "a_two"));
                }
                if rule == "train" && speed == "fast" {
                    assert_eq!(
                        (r["a_dim"], r["e_dim"], r["a_episodes"]),
                        ("0", "1106", "1")
                    );
                }
                cases += 1;
            }
            assert_eq!(codes.len(), 9);
        }
    }
    assert_eq!(cases, 72);
    let dense = table!("dense");
    assert_eq!(dense.len(), 24);
    for r in &dense {
        balance(r);
        assert_eq!(
            n(r, "steps"),
            1. + (n(r, "end") - n(r, "start")) * n(r, "rate")
        );
        let sampled = find(
            &long,
            &[
                ("code", r["code"]),
                ("law", r["law"]),
                ("action", r["action"]),
                ("dose", r["dose"]),
            ],
        );
        for k in ["a_one", "a_two", "a_multi"] {
            assert_eq!(r[k].is_empty(), sampled[k].is_empty(), "{r:?}");
        }
        if r["law"] == "fast" && r["action"] == "train" {
            assert_eq!(r["a_dim"], "0");
            assert_eq!(r["e_dim"], r["steps"]);
            assert_eq!(
                n(r, "a_singles"),
                1. + ((n(r, "end") - n(r, "a_one")) * n(r, "rate")).round()
            );
        }
    }
}

#[test]
fn a_remote_disturbance_arrives_at_the_nearest_edge_first() {
    let records = table!("cone");
    for law in ["instant", "wave", "fast"] {
        for source in ["point", "eye"] {
            let run = records
                .iter()
                .filter(|r| r["law"] == law && r["source"] == source);
            assert_eq!(run.clone().count(), 73);
            let at = |k| n(run.clone().find(|r| n(r, k) != 0.).unwrap(), "ticks");
            if law == "instant" {
                assert_eq!(at("outside"), 1.);
                assert_eq!(at("light"), 1.);
                continue;
            }
            let distance = n(run.clone().next().unwrap(), "distance");
            assert_eq!(at("density"), distance);
            assert_eq!(at("light"), distance);
            assert_eq!(at("p"), distance + 1.);
            assert_eq!(at("q"), distance + 1.);
            assert!(run.clone().all(|r| r["outside"] == "0"));
            if source == "point" {
                assert_eq!(distance, 60.);
            }
        }
    }
}

#[test]
fn loss_of_the_local_record_can_coexist_with_a_surviving_field_difference() {
    let effects = table!("effects");
    let at = |action, dose, t| {
        find(
            &effects,
            &[
                ("law", "wave"),
                ("branch", "free"),
                ("contrast", "b"),
                ("side", "both"),
                ("stage", "after"),
                ("action", action),
                ("dose", dose),
                ("t", t),
            ],
        )
    };
    let ratio = |t| n(at("once", "0.25", t), "light_l1") / n(at("once", "0", t), "light_l1");
    assert!((0.80..0.81).contains(&ratio("8.75")));
    assert!((2.77..2.78).contains(&ratio("12")));
    let dim = at("train", "0.5", "12");
    assert!(n(dim, "light_l1") > 0.009);
    for k in ["paid_inner", "paid_middle", "paid_outer"] {
        assert_eq!(n(dim, k), 0.);
    }
    let probes = table!("receipts");
    for t in ["12", "20"] {
        let cases = probes
            .iter()
            .filter(|r| r["law"] == "wave" && r["action"] == "train" && r["t"] == t);
        assert_eq!(cases.clone().count(), 18);
        for r in cases {
            assert_eq!(r["structural_pair"], "0");
            assert_eq!(r["visible_pair"], "0");
            assert_eq!(r["matched5"] == r["truth"], t == "20");
        }
    }
    let first = table!("trials");
    let repeats = |digits| {
        first.iter().filter(move |r| {
            r["family"] == "repeat" && r["digits"] == digits && r["dose"] == "0.25"
        })
    };
    assert_eq!(
        repeats("5").filter(|r| r["both_correct"] == "1").count(),
        18
    );
    assert_eq!(repeats("3").filter(|r| r["both_correct"] == "1").count(), 2);
    assert!(first
        .iter()
        .filter(|r| r["dose"] == "0")
        .all(|r| r["status"] == "missing"));
}

fn bins(r: &Row, digits: i32) -> [i64; 3] {
    ["inner", "middle", "outer"].map(|k| (n(r, k) * 10_f64.powi(digits)).round() as i64)
}

#[test]
fn a_new_beam_samples_motion_left_in_the_dark() {
    let black = table!("blackout");
    assert_eq!(black.len(), 3888);
    for side in black.chunks_exact(2) {
        let [a, b] = [&side[0], &side[1]];
        assert_eq!([a["port"], b["port"]], ["a", "b"]);
        for k in ["law", "code", "cut", "wait", "pattern", "paid_total"] {
            assert_eq!(a[k], b[k]);
        }
        assert_eq!(n(a, "dark_light"), 0.);
        let sum: f64 = side
            .iter()
            .map(|r| n(r, "inner") + n(r, "middle") + n(r, "outer"))
            .sum();
        assert!((sum - n(a, "source") / 4.).abs() < 1e-13);
        assert!((sum - n(a, "paid_total")).abs() < 1e-13);
        if a["pattern"] == "none" {
            assert_eq!(sum, 0.);
        }
        assert!(n(a, "err_budget") < 2e-11 && n(a, "err_spring") < 2e-11);
    }
    let classes = |cut, wait, pattern, digits| {
        let set = black.iter().filter(|r| {
            r["port"] == "a"
                && r["law"] == "wave"
                && r["cut"] == cut
                && r["wait"] == wait
                && r["pattern"] == pattern
        });
        assert_eq!(set.clone().count(), 9);
        set.map(|r| bins(r, digits)).collect::<BTreeSet<_>>().len()
    };
    for (wait, count) in [
        ("0.5", 8),
        ("1", 2),
        ("4", 4),
        ("8", 7),
        ("16", 4),
        ("32", 1),
        ("64", 1),
    ] {
        assert_eq!(classes("keep", wait, "striped", 7), count);
        assert_eq!(classes("keep", wait, "flat", 9), 1);
        assert_eq!(classes("both", wait, "striped", 9), 1);
    }
    assert_eq!(classes("keep", "0.5", "striped", 5), 1);
    assert_eq!(classes("keep", "0.5", "striped", 9), 9);
    assert_eq!(classes("strain", "0.5", "striped", 7), 7);
    assert_eq!(classes("rays", "0.5", "striped", 7), 9);
}

#[test]
fn payment_and_stopping_are_reconstructed_from_the_receipts() {
    let feedback = table!("feedback");
    // At zero decimals both ports stay open. Their tapes give independent
    // templates for each round, even after higher-precision readers stop.
    let mut templates = BTreeMap::<_, Vec<_>>::new();
    for r in feedback
        .iter()
        .filter(|r| r["digits"] == "0" && r["port"] == "a")
    {
        assert_eq!(r["attempts"], "8");
        templates
            .entry([r["law"], r["gate"], r["round"]])
            .or_default()
            .push(r);
    }
    assert_eq!(templates.len(), 32);
    let mut worlds = BTreeMap::<_, Vec<_>>::new();
    for r in &feedback {
        let bank = &templates[&[r["law"], r["gate"], r["round"]]];
        assert_eq!(bank.len(), 9);
        let digits = r["digits"].parse().unwrap();
        let input = bins(r, digits);
        // This check has neither the nearest label nor either ground truth.
        let partners = bank
            .iter()
            .filter(|t| input != [0; 3] && bins(t, digits) == input)
            .map(|t| &t["code"][1..])
            .collect::<BTreeSet<_>>();
        let decision = if partners.len() == 1 {
            *partners.first().unwrap()
        } else {
            "?"
        };
        assert_eq!(r["accepted"], decision);

        let key = ["law", "gate", "code", "digits"].map(|k| r[k]);
        worlds.entry(key).or_default().push(r);
    }
    assert_eq!(worlds.len(), 180);
    for ([law, _, _, _], tape) in &worlds {
        let mut total = 0.;
        let mut next = [1, 1];
        let mut counter = [0.; 2];
        let mut payments = [0; 2];
        let mut closed = [false; 2];
        for &r in tape {
            let i = usize::from(r["port"] == "b");
            assert!(!closed[i]);
            assert_eq!(n(r, "round"), next[i] as f64);
            let delta = if *law == "fast" { 0.25 } else { 0.5 };
            assert_eq!(n(r, "t"), 8.75 + delta * (next[i] - 1) as f64);
            assert_eq!(n(r, "decision_by"), n(r, "t") + delta / 2.);
            next[i] += 1;
            total += n(r, "paid");
            counter[i] += n(r, "paid");
            payments[i] += usize::from(n(r, "paid") > 0.);
            assert!((counter[i] - n(r, "inner") - n(r, "middle") - n(r, "outer")).abs() < 1e-12);
            if r["accepted"] != "?" {
                assert_eq!(r["squared_bins"], "0");
                assert!(r["nearest"].ends_with(r["accepted"]));
                closed[i] = true;
            }
        }
        for &r in tape {
            let i = usize::from(r["port"] == "b");
            assert_eq!(next[i] - 1, n(r, "attempts") as usize);
            assert_eq!(payments[i], n(r, "payments") as usize);
            assert_eq!(closed[i], r["final"] != "?");
            assert!(closed[i] || next[i] == 9);
            assert!((n(r, "cost") - total).abs() < 1e-12);
        }
    }
    for (digits, taps, answers, returned) in [
        ("2", ["8", "2"], ["?", "+"], false),
        ("3", ["1", "2"], ["-", "+"], true),
        ("5", ["1", "1"], ["-", "+"], true),
    ] {
        let observed = &worlds[&["fast", "train", "+-", digits]];
        assert_eq!([observed[0]["final_a"], observed[0]["final_b"]], answers);
        for r in observed {
            assert_eq!(r["attempts"], taps[usize::from(r["port"] == "b")]);
            assert_eq!(!r["a_two"].is_empty(), returned);
        }
    }
}

#[test]
fn a_fixed_shutter_replays_the_circuit_and_frozen_templates_can_fail() {
    let stops = table!("stops");
    assert_eq!(stops.len(), 81);
    let tap = |a: &str, b: &str| find(&stops, &[("taps_a", a), ("taps_b", b)]);
    assert!(stops.iter().all(|r| !r["a_one"].is_empty()));
    assert_eq!(stops.iter().filter(|r| !r["a_two"].is_empty()).count(), 52);
    assert_eq!(stops.iter().filter(|r| !r["e_two"].is_empty()).count(), 10);
    assert_eq!(tap("8", "0")["a_two"], "15.35");
    assert_eq!(tap("8", "1")["a_two"], "");
    assert_eq!(tap("8", "1")["a_multi"], "14.75");
    assert_eq!(tap("8", "2")["a_multi"], "");
    assert!(n(tap("6", "5"), "cost") > n(tap("8", "2"), "cost"));
    assert!(!tap("6", "5")["a_two"].is_empty());
    for a in 0..=8 {
        for b in 0..=8 {
            let r = tap(&a.to_string(), &b.to_string());
            assert_eq!(r["end"], "64");
        }
    }
    let transfer = table!("transfer");
    assert_eq!(transfer.len(), 24);
    for r in &transfer {
        if r["n"] == "240" && r["lag"] == "1" {
            let fixed = tap(r["attempts_a"], r["attempts_b"]);
            for key in ["cost", "a_one", "a_two", "a_multi", "e_one", "e_two"] {
                assert_eq!(fixed[key], r[key]);
            }
        }
        if r["digits"] == "2" {
            assert_eq!(
                [
                    r["attempts_a"],
                    r["attempts_b"],
                    r["answer_a"],
                    r["answer_b"]
                ],
                ["8", "2", "?", "+"]
            );
            assert_eq!(r["a_two"], "");
        }
        if r["digits"] == "5" {
            let calibrated = r["calibration"] == "local" || (r["n"] == "240" && r["lag"] == "1");
            assert_eq!(r["answer_b"] == "+", calibrated);
            assert_eq!(!r["a_two"].is_empty(), calibrated);
        }
    }
}

#[test]
fn the_orientation_contrast_survives_a_finer_blackout_grid() {
    let echo = table!("echo");
    assert_eq!(echo.len(), 450);
    for (size, rate) in [
        ("160", "160"),
        ("240", "240"),
        ("240", "480"),
        ("480", "480"),
        ("960", "960"),
    ] {
        let classes = |pattern, digits| {
            echo.iter()
                .filter(|r| {
                    r["n"] == size
                        && r["rate"] == rate
                        && r["wait"] == "0.5"
                        && r["pattern"] == pattern
                })
                .map(|r| bins(r, digits))
                .collect::<BTreeSet<_>>()
                .len()
        };
        assert_eq!(classes("flat", 9), 1);
        assert_eq!(classes("striped", 5), 1);
        assert_eq!(classes("striped", 9), 9);
        let signal = |code| {
            find(
                &echo,
                &[
                    ("n", size),
                    ("rate", rate),
                    ("wait", "0.5"),
                    ("pattern", "striped"),
                    ("code", code),
                ],
            )
        };
        let delta: f64 = ["inner", "middle", "outer"]
            .iter()
            .map(|k| (n(signal("+-"), k) - n(signal("-+"), k)).abs())
            .sum();
        assert!((1.1e-7..1.3e-7).contains(&delta));
    }
}

#[test]
fn a_change_of_reach_after_writing_differs_from_a_change_at_birth() {
    let reach = table!("reach");
    let controls = table!("controls");
    assert_eq!(reach.len(), 96);
    for r in &reach {
        assert_eq!(r["ready"], "1");
        balance(r);
    }
    let radius = |v| {
        find(
            &reach,
            &[
                ("code", "+-"),
                ("branch", "free"),
                ("dose", "0"),
                ("radius", v),
            ],
        )
    };
    assert_eq!(radius("120")["a_one"], "");
    assert_eq!(radius("90")["a_two"], "12.95");
    assert!(n(radius("15"), "a_dim") > 210.);
    let born = find(
        &controls,
        &[("law", "range"), ("radius", "90"), ("dose", "0")],
    );
    assert_ne!(
        (born["first"], born["second"], born["ready"]),
        ("2", "2", "1")
    );
    let channel = |rate, coupling, dose| {
        find(
            &controls,
            &[
                ("law", "channel"),
                ("rate", rate),
                ("coupling", coupling),
                ("dose", dose),
            ],
        )
    };
    assert_eq!(channel("240", "Strain", "0.25")["a_one"], "11.2");
    assert_eq!(channel("240", "Drift", "0.25")["a_one"], "");
    for k in ["a_one", "a_two", "a_multi", "spring", "work", "heat"] {
        assert_eq!(
            channel("1920", "Neither", "0")[k],
            channel("1920", "Neither", "0.5")[k]
        );
    }
}

#[test]
fn ten_payments_of_the_same_total_leave_two_distinct_futures() {
    let equal = table!("equal");
    assert_eq!(equal.len(), 28);
    let mut seen = BTreeSet::new();
    for r in &equal {
        assert_eq!(r["status"], "ok");
        assert!(seen.insert(["n", "rate", "mode", "taps_a", "taps_b"].map(|k| r[k])));
        balance(r);
        assert_eq!(r["limited"], "0");
        assert_eq!(n(r, "paid_taps"), n(r, "taps_a") + n(r, "taps_b"));
        assert_eq!(n(r, "steps"), 1. + (64. - 8.75) * n(r, "rate"));
        assert!((n(r, "cost") + n(r, "light") - 1.).abs() < 2e-11);
        assert!(
            (n(r, "prior") + n(r, "offer") * n(r, "last_fraction") - n(r, "cost")).abs() < 1e-13
        );
        assert_eq!(n(r, "returned_ticks") > 0., !r["a_two"].is_empty());
        let span = (n(r, "longest_ticks") - 1.).max(0.) / n(r, "rate");
        assert!((span - n(r, "longest_span")).abs() < 1e-10);
        assert!(n(r, "returned_ticks") >= n(r, "longest_ticks"));
        let count = [r["taps_a"], r["taps_b"]];
        if r["mode"] == "fixed" {
            assert_eq!(n(r, "last_fraction"), 0.5);
            match count {
                ["8", "0"] => assert!((14.2..14.3).contains(&n(r, "a_two"))),
                ["8", "1"] => assert!(!r["a_multi"].is_empty() && r["a_two"].is_empty()),
                ["6", "6"] => assert_eq!(!r["a_two"].is_empty(), r["n"] == "480"),
                _ => {}
            }
            continue;
        }
        assert_eq!(r["mode"], "matched");
        assert_eq!(r["paid_taps"], "10");
        assert_eq!(r["at_visible_pair"], "2");
        assert_eq!(r["steps"], r["e_dim"]);
        assert!((n(r, "cost") - 2. / 3.).abs() < 1e-13);
        assert!(!r["a_one"].is_empty());
        match count {
            ["5", "5"] => {
                assert_eq!(r["at_structural_pair"], "10");
                assert!(n(r, "a_multi") < n(r, "a_two"));
                assert!((0.86..0.92).contains(&span));
            }
            ["8", "2"] => {
                assert_eq!(r["at_structural_pair"], "7");
                assert_eq!([r["a_multi"], r["a_two"]], ["", ""]);
            }
            _ => panic!("unexpected equal-cost schedule"),
        }
    }
    assert_eq!(seen.iter().filter(|row| row[2] == "matched").count(), 8);
}
