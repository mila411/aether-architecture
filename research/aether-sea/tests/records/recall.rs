//! Reconstruct the claims independently of the trajectory solver.
use super::{find, n, rows, Row};
use std::collections::HashSet;

macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/recall/",
            $name,
            ".csv"
        )))
    };
}

const BINS: [&str; 8] = ["b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8"];

#[test]
fn only_complete_eyes_report_and_all_light_is_accounted_for() {
    let worlds = table!("world");
    assert_eq!(worlds.len(), 97);
    for r in &worlds {
        assert!(
            n(r, "err_total") < 1e-10 && n(r, "err_source") < 1e-10 && n(r, "err_strain") < 1e-10
        );
        assert!((n(r, "initial") - n(r, "bound") - n(r, "heat") - n(r, "emitted")).abs() < 1e-11);
        assert!((n(r, "emitted") - n(r, "flying") - n(r, "received")).abs() < 1e-11);
        assert!((n(r, "received") - n(r, "clock") - n(r, "spent") - n(r, "stored")).abs() < 1e-11);
        if r["status"] == "full" {
            assert!(n(r, "source") + n(r, "n") / 3. - 1. <= n(r, "front"));
            assert!(n(r, "front") <= n(r, "wake") && n(r, "wake") < n(r, "finish"));
            assert!((BINS.map(|k| n(r, k)).iter().sum::<f64>() - n(r, "stored")).abs() < 1e-11);
        } else {
            assert!(r["finish"].is_empty() && BINS.iter().all(|&k| r[k].is_empty()));
        }
    }
    for label in ["cue", "dark"] {
        let device = |setting| find(&worlds, &[("set", setting), ("case", label)]);
        assert_eq!(device("moving")["status"], "waiting");
        assert_eq!(device("wane")["bins"], "3");
        assert_eq!(device("wane")["status"], "spent");
        assert_eq!(device("slow")["status"], "recording");
    }
}

#[test]
fn the_fourier_peak_moves_with_the_material_and_has_a_lower_rival() {
    let a = table!("source");
    assert_eq!(a.len(), 394);
    for f in ["3", "4", "5"] {
        let peak = a
            .iter()
            .filter(|r| r["series"] == "sweep" && r["phase"] == "0" && r["f1"] == f)
            .max_by(|a, b| n(a, "emitted").total_cmp(&n(b, "emitted")))
            .unwrap();
        assert_eq!(peak["freq"], f);
        assert!(n(peak, "excess") > 0.11);
    }
    let b = table!("spectra");
    let lower = |power| {
        find(
            &b,
            &[
                ("test", "profile"),
                ("power", power),
                ("freq", "2"),
                ("phase", "0"),
                ("yield", "0.54"),
            ],
        )
    };
    assert!(n(lower("1"), "component") < 1e-13);
    assert_eq!(n(lower("1"), "emitted"), 0.);
    assert!((n(lower("4"), "component") - 0.4).abs() < 1e-13);
    assert!(n(lower("4"), "emitted") > 0.07);
    let control = |width| find(&b, &[("test", "round"), ("case", "dark"), ("width", width)]);
    assert_eq!(control("0")["first"], "351");
    assert_eq!(control("0.0001")["first"], "61");
    assert_eq!(control("0.0001")["detectable"], "351");
}

#[test]
fn the_delay_is_a_material_result_but_only_for_the_chosen_port() {
    let a = table!("course");
    assert_eq!(a.len(), 14400);
    for case in ["cue", "dark", "equal", "opposite"] {
        let mut incident = 0.;
        let mut first = None;
        let mut last = 0.;
        for r in a.iter().filter(|r| r["case"] == case) {
            incident += n(r, "incoming");
            assert!((incident - n(r, "emitted") - n(r, "bound") - n(r, "heat")).abs() < 1e-10);
            if n(r, "incoming") > 0. {
                last = n(r, "step");
            }
            if n(r, "return") > 0. {
                first.get_or_insert(n(r, "step"));
            }
        }
        match case {
            "dark" => assert_eq!((last, first), (91., Some(351.))),
            "cue" => assert_eq!(first, Some(374.)),
            _ => assert_eq!(first, None),
        }
    }
    let b = table!("twins");
    for kind in ["cue", "dark"] {
        for trial in ["matched", "same_age", "one_cell", "loss"] {
            let twin = |bias| find(&b, &[("case", kind), ("test", trial), ("bias", bias)]);
            let (x, y) = (twin("-1"), twin("1"));
            let distance = BINS
                .map(|k| (n(x, k) - n(y, k)).abs())
                .into_iter()
                .fold(0., f64::max);
            assert_eq!(distance < 1e-13, trial == "matched");
        }
    }
}

#[test]
fn ambiguous_patterns_are_not_unique_answers() {
    let a = table!("histories");
    assert_eq!(a.len(), 639);
    for row in a.iter().filter(|r| r["group"] == "base") {
        let delayed = find(
            &a,
            &[
                ("group", "shift"),
                ("old", row["old"]),
                ("next", row["next"]),
            ],
        );
        assert_eq!(n(delayed, "wake") - n(row, "wake"), 180.);
        assert!(BINS
            .into_iter()
            .all(|k| (n(row, k) - n(delayed, k)).abs() < 1e-13));
    }
    let distinct = |kind: &str, scale: f64| {
        a.iter()
            .filter(|r| r["group"] == "base" && (r["next"] == "cue") == (kind == "cue"))
            .map(|r| BINS.map(|k| (scale * n(r, k)).round() as i64))
            .collect::<HashSet<_>>()
            .len()
    };
    assert_eq!((distinct("cue", 1e6), distinct("dark", 1e6)), (3, 6));
    assert_eq!((distinct("cue", 1e8), distinct("dark", 1e8)), (9, 81));
    let scores = table!("scores");
    assert_eq!(scores.len(), 120);
    for r in &scores {
        assert_eq!(
            n(r, "attempts"),
            ["correct", "wrong", "outside", "missing", "tie"]
                .map(|k| n(r, k))
                .iter()
                .sum::<f64>()
        );
        if r["group"] == "clock" && r["digits"] == "8" {
            if r["rule"] == "near" {
                assert_eq!(n(r, "wrong"), n(r, "attempts") - 1.);
            } else {
                assert_eq!(n(r, "outside"), n(r, "attempts"));
            }
        }
    }
}

fn chain_flags(r: &Row) -> (bool, bool, &str) {
    (!r["a_emit"].is_empty(), n(r, "excess") > 0., r["status"])
}

#[test]
fn the_same_prompt_can_be_silent_or_start_two_more_instruments() {
    let rows = table!("chain");
    assert_eq!(rows.len(), 198);
    let a: Vec<_> = rows.iter().filter(|r| r["test"] == "scan").collect();
    assert_eq!(a.len(), 104);
    assert_eq!(a.iter().filter(|r| chain_flags(r).0).count(), 54);
    assert_eq!(a.iter().filter(|r| chain_flags(r).1).count(), 22);
    assert_eq!(a.iter().filter(|r| r["status"] == "full").count(), 32);
    for r in &rows {
        assert!(n(r, "error") < 1e-10);
        assert!((1. - n(r, "c_bound") - n(r, "c_heat") - n(r, "from_c")).abs() < 1e-10);
        assert!(
            (n(r, "from_c") - n(r, "escaped") - n(r, "delivered") - n(r, "travelling")).abs()
                < 1e-10
        );
        assert!(
            (n(r, "a_input") + n(r, "delivered")
                - n(r, "a_heat")
                - n(r, "a_bound")
                - n(r, "from_a"))
            .abs()
                < 1e-10
        );
        assert!((n(r, "from_a") * 0.05 - n(r, "flying") - n(r, "received")).abs() < 1e-10);
        match r["test"] {
            "scan" => assert!((n(r, "delivered") - n(a[0], "delivered")).abs() < 1e-13),
            "refine" => {
                let base = find(
                    &rows,
                    &[("test", "scan"), ("length", r["length"]), ("f", r["f"])],
                );
                assert_eq!(chain_flags(base), chain_flags(r));
            }
            "no_old" | "unison" | "closed" => assert!(r["a_emit"].is_empty()),
            "later" => assert!(r["finish"].is_empty()),
            _ => panic!("unrecognized chain test"),
        }
    }
}

#[test]
fn faint_light_can_start_a_clock_before_the_common_velocity_crosses() {
    let runs = table!("leak");
    let worlds = table!("world");
    assert_eq!(runs.len(), 225);
    let mut counts = [0; 4];
    let mut full_without_crossing = 0;
    for r in &runs {
        let awake = !r["wake"].is_empty();
        let crosses = n(r, "projection") > 0.54;
        assert_eq!(crosses, !r["crossing"].is_empty());
        assert_eq!(crosses, !r["earliest"].is_empty());
        if crosses {
            assert_eq!(n(r, "earliest"), n(r, "crossing") + n(r, "n") / 3. - 1.);
        }
        if awake {
            assert!(n(r, "wake") >= n(r, "front"));
            assert!(n(r, "front") >= n(r, "source") + n(r, "n") / 3. - 1.);
        }
        let (i, outcome) = if !awake {
            (0, "asleep")
        } else if !crosses {
            full_without_crossing += usize::from(r["status"] == "full");
            (1, "no_crossing")
        } else if n(r, "wake") < n(r, "earliest") {
            (2, "precursor")
        } else {
            (3, "unresolved")
        };
        assert_eq!(r["cause"], outcome);
        counts[i] += 1;
        assert!(n(r, "error") < 1e-10);
        assert_eq!(r["status"] == "full", !r["finish"].is_empty());
        assert!(BINS
            .iter()
            .all(|k| r[*k].is_empty() == r["finish"].is_empty()));
        if r["width"] == "0" {
            assert_eq!(r["source"], r["crossing"]);
            if r["threshold"] == "0.000001" {
                let baseline = find(
                    &worlds,
                    &[
                        ("set", "grid"),
                        ("case", r["case"]),
                        ("n", r["n"]),
                        ("rate", r["rate"]),
                    ],
                );
                for key in ["source", "front", "wake", "finish", "status"] {
                    assert_eq!(r[key], baseline[key]);
                }
                assert!(BINS.iter().all(|k| r[*k] == baseline[*k]));
            }
        }
    }
    assert_eq!(counts, [43, 86, 18, 78]);
    assert_eq!(full_without_crossing, 85);
    for (sites, rate) in [
        ("120", "240"),
        ("240", "240"),
        ("240", "480"),
        ("480", "480"),
    ] {
        let sensitive = |case, width| {
            find(
                &runs,
                &[
                    ("case", case),
                    ("n", sites),
                    ("rate", rate),
                    ("threshold", "0.000000000001"),
                    ("width", width),
                ],
            )
        };
        for label in ["dark", "cue"] {
            let early = sensitive(label, "0.01");
            assert!(n(early, "wake") < n(early, "crossing"));
        }
        let weak = sensitive("equal", "0.0001");
        assert_eq!(weak["cause"], "no_crossing");
        assert_eq!(weak["status"], "full");
    }
}
