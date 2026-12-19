//! Independent audits of what crossed the aperture. No solver calls.
use super::{find, n, rows, Row};
use std::collections::BTreeSet;

macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/afterlight/",
            $name,
            ".csv"
        )))
    };
}

const MESHES: [(&str, &str); 4] = [
    ("160", "160"),
    ("240", "240"),
    ("240", "480"),
    ("480", "480"),
];

fn tape(r: &Row) -> [f64; 8] {
    ["b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8"].map(|k| n(r, k))
}

fn bins(r: &Row, digits: i32) -> [i64; 8] {
    tape(r).map(|e| (e * 10f64.powi(digits)).round() as i64)
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-12, "{x:e} vs {y:e}");
}

#[test]
fn four_accounts_and_the_front_bound_hold_in_every_run() {
    let paid = table!("trials");
    let mut cases = 0;
    for r in paid
        .iter()
        .chain(&table!("hosts"))
        .chain(&table!("transfer"))
        .chain(&table!("waits"))
    {
        cases += 1;
        assert!(tape(r).into_iter().all(|x| x >= 0.));
        assert!(n(r, "err_budget") < 5e-13 && n(r, "err_spring") < 5e-14);
        close(n(r, "captured") + n(r, "discarded"), 1.);
        close(
            n(r, "captured"),
            n(r, "bound") + n(r, "heat") + n(r, "emitted"),
        );
        close(n(r, "emitted"), n(r, "flying") + n(r, "received"));
        close(n(r, "received"), tape(r).iter().sum());
        close(
            n(r, "spring"),
            n(r, "old_spring") + n(r, "work") - n(r, "dissipated"),
        );
        if r["first"].is_empty() {
            assert_eq!(tape(r), [0.; 8]);
            assert!(r["detectable"].is_empty());
        } else {
            assert!(n(r, "first") >= n(r, "gap") && n(r, "gap") > 0.);
        }
    }
    assert_eq!(cases, 306 + 738 + 146 + 468);
    let prior = rows(include_str!("../../../../docs/backaction/trials.csv"));
    for r in paid.iter().filter(|r| r["case"] == "free") {
        let old = find(
            &prior,
            &[
                ("family", "repeat"),
                ("code", r["code"]),
                ("dose", "0.25"),
                ("port", "a"),
                ("digits", "5"),
            ],
        );
        close(
            n(r, "captured"),
            n(old, "inner") + n(old, "middle") + n(old, "outer"),
        );
        let half = find(
            &paid,
            &[
                ("case", "half"),
                ("code", r["code"]),
                ("incident", r["incident"]),
            ],
        );
        for (a, b) in tape(r).into_iter().zip(tape(half)) {
            close(a, b);
        }
    }
}

#[test]
fn identical_local_energies_can_relay_the_stroke_but_a_phase_reset_loses_it() {
    let all = table!("envelope");
    assert_eq!(all.len(), 288);
    for (grid, rate) in MESHES {
        for case in ["phase", "fixed"] {
            let set: Vec<_> = all
                .iter()
                .filter(|r| r["n"] == grid && r["rate"] == rate && r["case"] == case)
                .collect();
            assert_eq!(set.len(), 36);
            let mut motion = BTreeSet::new();
            let mut erased = BTreeSet::new();
            let mut codes = BTreeSet::new();
            for &r in &set {
                assert_eq!(r["short"], "0");
                assert_eq!(r["limited"], "0");
                assert!(n(r, "err_map") < 1e-15 && n(r, "err_budget") < 5e-13);
                close(n(r, "retained"), n(set[0], "retained"));
                close(n(r, "retained") + n(r, "heat"), n(r, "captured"));
                close(n(r, "retained"), n(r, "emitted") + n(r, "bound"));
                close(n(r, "emitted"), n(r, "received") + n(r, "flying"));
                close(n(r, "received"), tape(r).iter().sum());
                if r["reset"] == "true" {
                    erased.insert(tape(r).map(f64::to_bits));
                } else {
                    assert!(codes.insert((r["code"], r["incident"])));
                    motion.insert(bins(r, 8));
                }
            }
            assert_eq!((motion.len(), erased.len(), codes.len()), (18, 1, 18));
        }
    }
}

#[test]
fn a_listener_with_its_own_strain_is_not_the_blank_eye() {
    let all = table!("hosts");
    for (grid, rate) in MESHES {
        let select = |case: &str| {
            all.iter()
                .filter(|r| r["n"] == grid && r["rate"] == rate && r["case"] == case)
                .map(|r| bins(r, 7))
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(select("eye"), BTreeSet::from([[0; 8]]));
        assert_eq!(select("off"), BTreeSet::from([[0; 8]]));
        assert_eq!(select("settled").len(), 18);
        assert_eq!(select("erase").len(), 9);
    }
    let tails = table!("tails");
    for group in tails.chunks_exact(2) {
        let (a, b) = (&group[0], &group[1]);
        assert_eq!((a["incident"], b["incident"]), ("direct", "reverse"));
        for r in group {
            assert!(n(r, "peak") < 4e-18);
            close(n(r, "emitted"), n(r, "captured"));
            close(n(r, "received"), tape(r).iter().sum::<f64>() + n(r, "tail"));
        }
        close(n(a, "emitted"), n(b, "emitted"));
        assert!((n(a, "received") - n(b, "received")).abs() > 1e-7);
    }
}

#[test]
fn the_shutter_can_reopen_without_receiving_light_during_the_gap() {
    let states = table!("shutters");
    let power = table!("power");
    assert_eq!(states.len(), 7 * 961);
    for track in states.chunks_exact(961) {
        let share = track[0]["retained"];
        let r = find(
            &power,
            &[
                ("retained", share),
                ("incident", "direct"),
                ("code", "+-"),
                ("n", "240"),
                ("rate", "240"),
            ],
        );
        let mut transitions = Vec::new();
        let mut open = 0;
        for (i, pair) in track.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            assert_eq!(n(b, "step"), (i + 1) as f64);
            let on = n(b, "aperture") > 0.;
            if on != (n(a, "aperture") > 0.) {
                transitions.push(i + 1);
            }
            if !on {
                assert_eq!(n(a, "received"), n(b, "received"));
            }
            open += usize::from(on);
        }
        close(n(r, "open"), open as f64);
        close(n(r, "received"), n(&track[960], "received"));
        if share == "0.5" {
            assert_eq!(transitions, [366, 584, 766]);
        }
    }
    for r in &power {
        close(n(r, "captured") * (1. - n(r, "retained")), n(r, "heat"));
        close(
            n(r, "captured"),
            n(r, "heat") + n(r, "emitted") + n(r, "bound"),
        );
        match r["retained"] {
            "0" => assert_eq!(n(r, "received"), 0.),
            "0.5" => assert_eq!((r["gaps"], r["reopen"]), ("2", "1")),
            "1" => close(n(r, "open"), 4. * n(r, "rate")),
            _ => (),
        }
    }
}

#[test]
fn blind_scores_include_refusals_and_confident_mistakes() {
    let scores = table!("scores");
    assert_eq!(scores.len(), 1860);
    for (rule, expected, other) in [
        ("guard", [148, 12, 20], [6, 40, 98]),
        ("shape", [148, 0, 32], [0, 4, 140]),
        ("exact", [9, 0, 171], [0, 0, 144]),
    ] {
        let mut tests = [0; 3];
        let mut crossed = [0; 3];
        for r in scores
            .iter()
            .filter(|r| r["rule"] == rule && r["calibration"] == "settled")
        {
            let index = if r["answer"] == "??" {
                2
            } else {
                usize::from(r["answer"] != r["code"])
            };
            match r["case"] {
                "host_00" | "settled" => (),
                "outside" => assert_eq!(r["answer"], if rule == "exact" { "??" } else { "+0" }),
                k if k.starts_with("host_") => crossed[index] += 1,
                _ => tests[index] += 1,
            }
        }
        assert_eq!(tests, expected);
        assert_eq!(crossed, other);
    }
    let trial = table!("trials");
    let holds = table!("waits");
    let input = find(
        &holds,
        &[
            ("case", "hold"),
            ("code", "0+"),
            ("incident", "direct"),
            ("wait", "0.28125"),
        ],
    );
    let matches: Vec<_> = trial
        .iter()
        .filter(|r| r["case"] == "free" && bins(r, 5) == bins(input, 5))
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0]["code"], "++");
    assert_ne!(bins(matches[0], 7), bins(input, 7));
    assert_eq!(
        holds
            .iter()
            .filter(|r| r["case"] == "hold" && bins(r, 5) == bins(input, 5))
            .count(),
        4
    );
}

#[test]
fn old_light_can_identify_the_past_even_with_a_silent_emitter() {
    let data = table!("shared");
    assert_eq!(data.len(), 216);
    let hosts = table!("hosts");
    for r in &data {
        let returned = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"].map(|k| n(r, k));
        for (part, all) in returned.into_iter().zip(tape(r)) {
            assert!((0. ..=all + 1e-14).contains(&part));
        }
        close(n(r, "new_received"), returned.iter().sum());
        close(n(r, "received"), tape(r).iter().sum());
        close(
            n(r, "captured") + n(r, "background") + n(r, "discarded"),
            1.,
        );
        close(
            n(r, "captured"),
            n(r, "bound") + n(r, "heat") + n(r, "emitted"),
        );
        close(n(r, "emitted"), n(r, "new_flying") + n(r, "new_received"));
        close(
            n(r, "background") + n(r, "emitted"),
            n(r, "flying") + n(r, "received"),
        );
        assert!(n(r, "err_budget") < 5e-13 && n(r, "err_spring") < 5e-14);
        assert_eq!(r["limited"], "0");
        if r["source"] == "off" {
            assert_eq!(r["new_first"], "");
            assert_eq!(returned, [0.; 8]);
            assert_eq!(n(r, "emitted"), 0.);
        } else {
            assert!(n(r, "new_first") >= n(r, "gap"));
        }
        if r["case"] == "dark" {
            assert_eq!(n(r, "background"), 0.);
            assert_eq!(r["first"], r["new_first"]);
            for (a, b) in returned.into_iter().zip(tape(r)) {
                close(a, b);
            }
            if r["n"] == "240" && r["rate"] == "240" && r["source"] == "on" {
                let same = format!("host_{}", r["code"]);
                let prior = find(
                    &hosts,
                    &[("case", &same), ("code", r["code"]), ("incident", "direct")],
                );
                assert_eq!(tape(r), tape(prior));
            }
        } else {
            assert_eq!(r["first"], "1");
            assert_eq!(n(r, "discarded"), 0.);
            if r["source"] == "on" {
                let off = find(
                    &data,
                    &[
                        ("n", r["n"]),
                        ("rate", r["rate"]),
                        ("case", "lit"),
                        ("code", r["code"]),
                        ("source", "off"),
                    ],
                );
                let factor = (n(r, "received") - n(off, "received")) / n(r, "new_received");
                assert!((17.59..26.68).contains(&factor));
                assert!(n(r, "open") < n(off, "open"));
            }
        }
    }
    for (grid, rate) in MESHES {
        for (case, source, distinct) in [
            ("lit", "on", 9),
            ("lit", "off", 9),
            ("dark", "on", 9),
            ("dark", "off", 1),
        ] {
            let tapes: BTreeSet<_> = data
                .iter()
                .filter(|r| {
                    r["case"] == case
                        && r["n"] == grid
                        && r["rate"] == rate
                        && r["source"] == source
                })
                .map(|r| bins(r, 7))
                .collect();
            assert_eq!(tapes.len(), distinct);
        }
    }
}

#[test]
fn changing_the_shutter_and_redirecting_old_light_have_opposite_signs() {
    let data = table!("gates");
    let natural = table!("shared");
    assert_eq!(data.len(), 144);
    for quad in data.chunks_exact(4) {
        let at = |port, gate| find(quad, &[("source", port), ("gate", gate)]);
        let (a, b, c, d) = (
            at("on", "on"),
            at("off", "on"),
            at("off", "off"),
            at("on", "off"),
        );
        for x in [a, b, c, d] {
            for k in ["n", "rate", "code"] {
                assert_eq!(x[k], a[k]);
            }
            assert_eq!(x["limited"], "0");
            assert!(n(x, "err_budget") < 5e-13 && n(x, "err_spring") < 5e-14);
            close(n(x, "received"), tape(x).iter().sum());
            close(n(x, "emitted"), n(x, "new_flying") + n(x, "new_received"));
            if x["source"] == x["gate"] {
                let live = find(
                    &natural,
                    &[
                        ("n", x["n"]),
                        ("rate", x["rate"]),
                        ("code", x["code"]),
                        ("case", "lit"),
                        ("source", x["source"]),
                    ],
                );
                assert_eq!(tape(x), tape(live));
                for k in ["received", "new_received", "open", "emitted", "flying"] {
                    assert_eq!(x[k], live[k]);
                }
            }
        }
        for (on, off) in [(a, b), (d, c)] {
            assert_eq!(on["exposure"], off["exposure"]);
            assert_eq!(on["open"], off["open"]);
            assert_eq!(n(off, "new_received"), 0.);
            assert!(n(on, "received") - n(on, "new_received") > n(off, "received"));
        }
        for (changed, prior) in [(a, d), (b, c)] {
            assert!(n(changed, "exposure") < n(prior, "exposure"));
            assert!(n(changed, "received") < n(prior, "received"));
        }
        let [x, y, z, w] = [a, b, c, d].map(|r| n(r, "received"));
        assert!((0.00013..0.00018).contains(&(x - y - w + z)));
        close((x - y) + (y - z), x - z);
        close((w - z) + (x - w), x - z);
    }
}
