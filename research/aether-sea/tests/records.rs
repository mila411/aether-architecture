//! Audit the archived numerical claims without repeating long experiments
//! in the debug test suite. Live dynamics and process tests are separate.
use std::collections::BTreeMap;

type Row = BTreeMap<&'static str, &'static str>;
fn rows(text: &'static str) -> Vec<Row> {
    let mut lines = text.lines();
    let columns = lines.next().unwrap().split(',').collect::<Vec<_>>();
    lines
        .map(|line| {
            let fields = line.split(',').collect::<Vec<_>>();
            assert_eq!(columns.len(), fields.len());
            let row: Row = columns.iter().copied().zip(fields).collect();
            assert_eq!(row.len(), columns.len());
            for value in row.values() {
                if let Ok(x) = value.parse::<f64>() {
                    assert!(x.is_finite());
                }
            }
            row
        })
        .collect()
}
fn n(r: &Row, key: &str) -> f64 {
    r[key].parse().unwrap()
}
fn find<'a>(records: &'a [Row], keys: &[(&str, &str)]) -> &'a Row {
    let mut matches = records
        .iter()
        .filter(|r| keys.iter().all(|(k, v)| r[*k] == *v));
    let hit = matches.next().unwrap_or_else(|| panic!("missing {keys:?}"));
    assert!(matches.next().is_none(), "ambiguous {keys:?}");
    hit
}

#[test]
fn growth_radiation_and_recoil_have_silent_controls() {
    let drops = rows(include_str!("../../../docs/phase3/holes.csv"));
    for size in ["25", "50", "75", "100"] {
        let sample = |t| find(&drops, &[("n", size), ("case", "birth"), ("t", t)]);
        assert_eq!(sample("0")["count"], "0");
        assert_eq!(n(sample("0"), "light"), 0.);
        let end = sample("40");
        assert_eq!((end["min_since_8"], end["max_since_8"]), ("1", "1"));
        assert!(n(end, "peak_outside") > 0.003 && n(end, "x") > 4.);
        assert!(n(end, "exported") > 0.);
    }
    for case in ["no_skew", "no_optics"] {
        let dark = find(&drops, &[("case", case), ("t", "40")]);
        assert_eq!(n(dark, "light"), 0.);
    }
    let recoil = rows(include_str!("../../../docs/phase3/recoil.csv"));
    let signed = |sign| {
        find(
            &recoil,
            &[
                ("case", "rest"),
                ("sign", sign),
                ("strength", "0.25"),
                ("n", "128"),
                ("t", "36"),
            ],
        )
    };
    assert!(n(signed("1"), "near_px") > 0.07);
    assert!(n(signed("1"), "near_optical_px").abs() < 1e-4);
    assert!((n(signed("1"), "x") + n(signed("-1"), "x")).abs() < 1e-6);
}

#[test]
fn material_echoes_are_checked_against_self_emission() {
    let births = rows(include_str!("../../../docs/phase3/genesis.csv"));
    let trial = |case, partner| find(&births, &[("case", case), ("partner", partner)]);
    for r in &births {
        assert_eq!(r["initial_cores"], "0");
        assert_eq!(n(r, "initial_light"), 0.);
    }
    for name in ["still", "forward", "reverse", "coarse", "fine", "time"] {
        let pair = trial(name, "true");
        for dial in ["a", "b"] {
            let total = n(pair, &format!("steps_{dial}"));
            let seen = n(pair, &format!("samples_{dial}"));
            assert!(seen > 0. && seen < total);
        }
        assert_eq!(pair["final_cores"], "2");
        for col in ["a_return", "z_return"] {
            assert!(!pair[col].is_empty());
            assert!(trial(name, "false")[col].is_empty());
            assert!(trial("quiet", "true")[col].is_empty());
            assert!(trial("decoupled", "true")[col].is_empty());
            assert!(!trial("both_bright", "false")[col].is_empty());
        }
    }
    let out = trial("cross_cut", "true");
    assert_eq!(out["lost_a"], "true");
    assert_eq!(out["final_cores"], "2");
    let origins = rows(include_str!("../../../docs/phase3/origins.csv"));
    for r in &origins {
        let d = 0.5 * (n(r, "return_a") - n(r, "phase_a"));
        assert!((d - n(r, "range")).abs() < 1e-8);
        assert!((n(r, "phase_a") + d - n(r, "phase_b") - n(r, "correction")).abs() < 1e-8);
    }
}

#[test]
fn the_optical_construction_does_not_force_agreement_between_arms() {
    let clocks = rows(include_str!("../../../docs/phase3/clocks.csv"));
    let read = |arm, g| find(&clocks, &[("case", "standard"), ("arm", arm), ("ramp", g)]);
    let diff = |g| n(read("along", g), "radar_turns") - n(read("across", g), "radar_turns");
    assert!(diff("0").abs() < 1e-8);
    assert!(diff("0.5") > 0.05);
    assert!(n(read("along", "-0.3"), "add_to_b") > 0.);
    assert!(n(read("along", "0.3"), "add_to_b") < 0.);
    for name in ["alone", "unlit", "uncoupled"] {
        assert!(find(&clocks, &[("case", name)])["radar_turns"].is_empty());
    }
    let front = rows(include_str!("../../../docs/phase3/front.csv"));
    let moving = front.iter().filter(|r| r["ramp"] == "0.5");
    assert!(moving.clone().count() >= 64);
    for r in moving {
        assert!(n(r, "local_centre").abs() < 0.3);
        assert!(n(r, "lab_centre") < -2.5);
        assert!((n(r, "local_a") - n(r, "local_b")).abs() > 0.1);
        assert!(n(r, "local_residual") < 0.01);
    }
}

#[test]
fn arrival_delay_and_quadrature_errors_are_different_things() {
    let asynchronous = rows(include_str!("../../../docs/phase3/async.csv"));
    for row in &asynchronous {
        assert_eq!(row["serial_equal"], "true");
        if row["delayed"] == "true" {
            assert_eq!(row["delay_equal"], "true");
        }
    }
    let trial = |name| find(&asynchronous, &[("case", name), ("delayed", "false")]);
    let first = trial("crossing");
    assert!(n(first, "max_gap") > 200. && n(first, "y") > 2.4);
    for metric in ["rms", "seam_rms"] {
        assert!(n(trial("finer"), metric) < 0.1 * n(first, metric));
    }
    let scatter = rows(include_str!("../../../docs/phase3/scatter.csv"));
    let at = |case| find(&scatter, &[("case", case), ("t", "60"), ("ticks", "10")]);
    assert_eq!(at("uniform")["cores"], "0");
    assert_eq!(at("uniform_flight")["cores"], "0");
    assert!(n(at("uniform_async"), "grad_y") > 1.);
    assert_eq!(n(at("uniform_async"), "grad_x"), 0.);
    assert!(n(at("mist_flight"), "grad_x") > 1.);
    assert_eq!(at("mist_flight")["cores"], "2");
}

#[test]
fn memory_has_a_late_return_and_depends_on_the_physical_detector() {
    let memory = rows(include_str!("../../../docs/phase3/memory.csv"));
    for r in &memory {
        for value in ["hand_diff", "intensity_diff", "light_intensity_diff"] {
            assert_eq!(n(r, value), 0.);
        }
        assert_eq!(r["fine"] == "1", n(r, "peak_tilt") >= 1e-6);
    }
    for ticks in ["8", "16"] {
        let history = |turn| find(&memory, &[("ear", "1"), ("ticks", ticks), ("turn", turn)]);
        assert_eq!(history("12")["fine"], "1");
        assert_eq!(history("13")["fine"], "0");
        assert_eq!(history("14")["fine"], "1");
        assert!(n(history("13"), "raw_peak") < 1e-6 && n(history("14"), "raw_peak") > 1e-6);
        let last = memory
            .iter()
            .filter(|r| r["ticks"] == ticks && r["fine"] == "1")
            .map(|r| n(r, "turn") as u32)
            .max();
        assert_eq!(last, Some(15));
    }
    let remains = rows(include_str!("../../../docs/phase3/remains.csv"));
    let last = |name| find(&remains, &[("case", name), ("t", "264")]);
    assert_eq!(last("mirror")["identical"], "false");
    assert_eq!(n(last("mirror"), "max_hand"), 0.);
    assert!(n(last("bright"), "max_hand") > 0.0002);
    assert_eq!(n(last("bright_isolated"), "max_hand"), 0.);
    let white = rows(include_str!("../../../docs/phase3/white.csv"));
    let ear = |name| find(&white, &[("case", name), ("ear", "3"), ("seed", "93")]);
    let q = ear("standard");
    assert!(n(q, "light_modes") > 4. * n(q, "tilt_modes"));
    assert!(n(ear("slow_release"), "tilt_modes") < n(ear("fast_release"), "tilt_modes"));
    assert!(n(ear("uncoupled"), "light_rms") > 0.);
    assert_eq!(n(ear("uncoupled"), "tilt_rms"), 0.);
}

#[test]
fn a_false_null_survives_refinement_but_fails_the_absence_control() {
    let speeds = rows(include_str!("../../../docs/phase3/speeds.csv"));
    let read = |case, arm, recovery| {
        find(
            &speeds,
            &[("case", case), ("arm", arm), ("recovery", recovery)],
        )
    };
    for case in ["equal", "fine"] {
        let along = read(case, "along", "2");
        let across = read(case, "across", "2");
        assert!((n(along, "radar_turns") - n(across, "radar_turns")).abs() < 0.002);
        assert_eq!(along["passes_absence"], "false");
        assert!((n(along, "a_return") - n(along, "alone_return")).abs() < 0.001);
        let late = read(case, "along", "2.8");
        assert_eq!(late["passes_absence"], "true");
        assert!(n(late, "radar_turns") - n(read(case, "across", "2.8"), "radar_turns") > 0.05);
    }
}

#[test]
fn switching_the_sign_of_the_illumination_exchanges_the_two_displacements() {
    let r = rows(include_str!("../../../docs/phase3/recoil.csv"));
    let displacement = |skew, strength| {
        n(
            find(
                &r,
                &[
                    ("case", "birth"),
                    ("n", "128"),
                    ("t", "36"),
                    ("sign", "1"),
                    ("skew", skew),
                    ("strength", strength),
                ],
            ),
            "x",
        )
    };
    let (plus, minus) = ("0.25", "-0.25");
    assert_eq!(displacement("0", plus), displacement("0", minus));
    assert!(displacement("0.035", minus) > displacement("0.035", plus) + 0.03);
    assert_eq!(displacement("0.035", plus), displacement("-0.035", minus));
    assert_eq!(displacement("0.035", minus), displacement("-0.035", plus));
}

#[test]
fn later_readers_can_miss_the_emission_and_then_mistake_a_different_crest() {
    let rows = rows(include_str!("../../../docs/phase3/handoff.csv"));
    for r in &rows {
        assert_eq!(n(r, "bytes") as usize, 128 * 128 * aether_sea::BYTES);
        assert!((n(r, "joined_adjustment") + 0.13).abs() < 0.005);
        assert!(n(r, "field_rms") < 1e-4);
        let cut = n(r, "cut");
        assert_eq!(r["late_adjustment"].is_empty(), cut >= 5.);
        assert!(!r["late_b"].is_empty());
        assert_eq!(r["b_same_mark"] == "true", cut <= 18.);
    }
}

#[test]
fn asynchronous_observers_separate_late_returns_from_sampling_artifacts() {
    let wake = rows(include_str!("../../../docs/phase3/wake.csv"));
    for dt in ["0.16", "0.1"] {
        let subset = |kind| {
            wake.iter()
                .filter(move |r| r["case"] == kind && r["max_step"] == dt)
        };
        let first = find(
            &wake,
            &[
                ("case", "paired"),
                ("max_step", dt),
                ("turn", "1"),
                ("ear", "0"),
            ],
        );
        let third = find(
            &wake,
            &[
                ("case", "paired"),
                ("max_step", dt),
                ("turn", "1"),
                ("ear", "2"),
            ],
        );
        assert_ne!(first["samples"], third["samples"]);
        for case in ["paired", "separate"] {
            let turns = subset(case)
                .filter(|r| r["opposed"] == "1")
                .map(|r| n(r, "turn") as u32);
            assert_eq!(turns.max(), Some(15));
            for (turn, expected) in [("13", "0"), ("14", "1")] {
                let row = find(
                    &wake,
                    &[
                        ("case", case),
                        ("max_step", dt),
                        ("turn", turn),
                        ("ear", "1"),
                    ],
                );
                assert_eq!(row["opposed"], expected);
            }
        }
        assert!(subset("paired").all(|x| n(x, "hand_diff") == 0. && n(x, "intensity_diff") == 0.));
        assert!(subset("repeat").any(|x| x["fine"] == "1"));
        assert!(subset("repeat").all(|x| x["hand_diff"].is_empty()));
        assert_eq!(
            subset("repeat").filter(|x| x["opposed"] == "1").count(),
            usize::from(dt == "0.16")
        );
    }
}

#[test]
fn the_shear_spectrum_and_finite_arrival_windows_are_distinct() {
    let modes = rows(include_str!("../../../docs/dilemma/modes.csv"));
    assert_eq!(modes.len(), 20);
    for r in &modes {
        let c2 = n(r, "g") / n(r, "rho");
        let delta = c2 * n(r, "k_grid").powi(2) - (0.5 / n(r, "tau")).powi(2);
        assert!((delta - n(r, "delta")).abs() < 2e-7);
        if delta < 0. {
            assert!(r["first_zero"].is_empty() && r["omega_read"].is_empty());
        } else {
            assert!((n(r, "omega_read") / delta.sqrt() - 1.).abs() < 0.002);
        }
    }

    let pulses = rows(include_str!("../../../docs/dilemma/pulses.csv"));
    let packet = |amplitude, travel, steps, points| {
        find(
            &pulses,
            &[
                ("thin", "2.0000000000e-6"),
                ("amplitude", amplitude),
                ("travel", travel),
                ("steps", steps),
                ("points", points),
            ],
        )
    };
    let weak = packet("1.000000e-9", "16", "1280", "20");
    assert!((n(weak, "crest_speed") - 4.).abs() < 0.01);
    let short = packet("1.000000e-2", "16", "640", "10");
    assert!(short["t_far"].is_empty() && short["crest_speed"].is_empty());
    assert!(n(short, "min_far") < -1e-5 && n(short, "flux_fraction") > 0.);
    let long = packet("1.000000e-2", "64", "2560", "10");
    assert!((11.9..12.1).contains(&n(long, "t_far")));
}

#[test]
fn a_scaling_of_strain_preserves_travel_but_changes_transmission() {
    let summary = rows(include_str!("../../../docs/dilemma/overview.csv"));
    let sample = |case| find(&summary, &[("case", case)]);
    assert!(sample("all")["x24"].is_empty());
    assert!(n(sample("surface"), "x24") < 0.02 * n(sample("bypass"), "x24"));
    assert!(n(sample("flow"), "x24") > 0.95 * n(sample("bypass"), "x24"));
    let scale = rows(include_str!("../../../docs/dilemma/scale.csv"));
    let mut speeds = Vec::new();
    for row in scale.iter().filter(|r| r["case"] == "scaled") {
        let c = n(row, "c_inf");
        speeds.push(c);
        assert!((n(row, "thin") * c.powi(3) - 2e-6 * 64.).abs() < 1e-12);
        assert!((n(row, "x24") - 2.775).abs() < 0.001);
        assert!((n(row, "weak_speed") / c - 1.).abs() < 0.012);
        if c == 16. {
            assert!(n(row, "strong_flux") < 0.004 * n(row, "weak_flux"));
        }
    }
    assert_eq!(speeds, [1., 2., 4., 8., 16.]);
    let bodies = rows(include_str!("../../../docs/dilemma/bodies.csv"));
    let end = |case| find(&bodies, &[("case", case), ("n", "60"), ("t", "24")]);
    assert!(end("stiff_fixed")["x"].is_empty());
    assert!((n(end("flow"), "x") - n(end("stiff_scaled"), "x")).abs() < 2e-4);
}

#[test]
fn slow_motion_costs_heat_even_after_removing_the_resting_clock() {
    let slow = rows(include_str!("../../../docs/dilemma/slow.csv"));
    for row in slow
        .iter()
        .filter(|r| r["case"] == "flow" && r["ramp"] == "0.0008")
    {
        assert!((n(row, "x_plus") + n(row, "x_minus")).abs() < 1e-9);
        assert!((0.0001..0.00011).contains(&n(row, "free_v_over_c")));
        assert!((0.87..0.92).contains(&n(row, "x_over_free")));
        assert!(n(row, "differential_error").abs() < n(row, "extra_heat") * 1e-3);
        assert!(n(row, "rest_heat") > n(row, "extra_heat") * 1e5);
    }
    let coarse = rows(include_str!("../../../docs/dilemma/lifetime.csv"));
    let fine = rows(include_str!("../../../docs/dilemma/lifetime_fine.csv"));
    for (file, case, t1, t2) in [
        (&coarse, "still", "264", "268"),
        (&coarse, "flow", "264", "268"),
        (&fine, "flow", "260", "264"),
    ] {
        let at = |t| find(file, &[("case", case), ("t", t)]);
        assert_eq!(at(t1)["count"], "1");
        assert_eq!(at(t2)["count"], "0");
        assert!(at("320")["x"].is_empty() && n(at("320"), "spin_fraction") > 0.29);
    }
}

#[test]
fn two_surviving_clocks_can_lose_their_optical_link() {
    let windows = rows(include_str!("../../../docs/dilemma/windows.csv"));
    let sample = |case| find(&windows, &[("case", case)]);
    assert_eq!(n(sample("no_flash"), "tilt_b"), 0.);
    assert_eq!(n(sample("split_uncoupled"), "tilt_b"), 0.);
    assert!(n(sample("split_uncoupled"), "light_b").abs() > 1e-8);
    assert!(n(sample("fine"), "tilt_b").abs() < 1e-14);
    assert!(n(sample("split_fine"), "tilt_b") < -3e-8);
    let peers = rows(include_str!("../../../docs/dilemma/peers.csv"));
    for (axes, text) in [
        ("All", include_str!("../../../docs/dilemma/joint.csv")),
        ("Split", include_str!("../../../docs/dilemma/split.csv")),
    ] {
        let raw = rows(text);
        let outcome = |case| find(&peers, &[("case", case), ("axes", axes)]);
        let base = outcome("base");
        assert_eq!(outcome("delayed")["delay_equal"], "true");
        assert_eq!(base["count"], "2");
        for (ear, key, peak) in [("A", "samples_a", "tilt_a"), ("B", "samples_b", "tilt_b")] {
            let stream = raw.iter().filter(|r| r["ear"] == ear);
            assert_eq!(stream.clone().count(), n(base, key) as usize);
            let top = stream
                .map(|v| n(v, "tilt"))
                .max_by(|x, y| x.abs().total_cmp(&y.abs()))
                .unwrap();
            assert!((top / n(base, peak) - 1.).abs() < 1e-9);
        }
        for row in [base, outcome("fine")] {
            assert!((1.7..1.8).contains(&n(row, "turns_b")));
            assert_eq!(n(row, "tilt_b").abs() > 1e-9, axes == "Split");
        }
    }
}

#[test]
fn light_range_bounds_stress_amplitude_and_not_dissipated_energy() {
    let limits = rows(include_str!("../../../docs/dilemma/limit.csv"));
    assert_eq!(limits.len(), 12);
    for r in &limits {
        assert_eq!(n(r, "amplitude_at_limit"), n(r, "fraction"));
        let tau = n(r, "tau_min");
        assert!((n(r, "eta_min") / n(r, "rho") / n(r, "nu_min") - 1.).abs() < 1e-9);
        let x = n(r, "probe") * tau;
        let ratio = n(r, "min_modulus_ratio");
        assert!((ratio - x / x.hypot(1.)).abs() < 1e-9);
        assert!(
            (n(r, "storage_at_limit").hypot(n(r, "loss_at_limit")) / n(r, "g") - ratio).abs()
                < 1e-9
        );
    }
    let exam = |distance, probe| {
        find(
            &limits,
            &[("rho", "0.25"), ("distance", distance), ("probe", probe)],
        )
    };
    assert!(n(exam("10", "0.0002"), "min_modulus_ratio") < 0.001);
    let a = exam("10", "0.69");
    let b = exam("10000", "0.69");
    assert!(n(b, "min_modulus_ratio") > n(a, "min_modulus_ratio"));
    assert!(n(b, "loss_at_limit") < n(a, "loss_at_limit"));
}

#[test]
fn a_late_peak_on_the_source_survives_removal_of_the_distant_clock() {
    let echo = rows(include_str!("../../../docs/dilemma/echo.csv"));
    for axes in ["All", "Split"] {
        let run = |amp, partner| {
            find(
                &echo,
                &[("axes", axes), ("amplitude", amp), ("partner", partner)],
            )
        };
        let pair = run("0.05", "true");
        let single = run("0.05", "false");
        assert!(run("0.00001", "true")["return"].is_empty());
        assert!(n(pair, "turns_a") > 3.4 && n(pair, "turns_b") > 3.4);
        assert_eq!(pair["complete"], "false");
        assert!(pair["reception"].is_empty());
        assert!(single["turns_b"].is_empty());
        assert!(n(pair, "return") > n(pair, "emission") + 2.);
        assert!((n(pair, "return") - n(single, "return")).abs() < 2e-5);
    }
}

#[test]
fn the_constitutive_control_can_be_applied_to_the_same_saved_strains() {
    let table = rows(include_str!("../../../docs/dilemma/inspect.csv"));
    for tank in ["start", "joint", "split"] {
        let read = |mode, origin| {
            find(
                &table,
                &[("snapshot", tank), ("mode", mode), ("origin", origin)],
            )
        };
        for mode in ["joint", "split"] {
            let inside = read(mode, "core");
            let outside = read(mode, "outside");
            assert_eq!(n(inside, "edges") + n(outside, "edges"), 2. * 72. * 72.);
            if tank == "start" || mode == "split" {
                assert!(n(inside, "min_tau_w") > 1.99);
            } else {
                assert!(n(inside, "max_tau_w") < 0.004);
                assert!(n(inside, "median_tau_w") < 0.02 * n(outside, "median_tau_w"));
            }
        }
    }
}

#[path = "records/paradox.rs"]
mod paradox;

#[path = "records/frames.rs"]
mod frames;

#[path = "records/origin.rs"]
mod origin;

#[path = "records/resonance.rs"]
mod resonance;

#[path = "records/continuity.rs"]
mod continuity;

#[path = "records/fusion.rs"]
mod fusion;

#[path = "records/backaction.rs"]
mod backaction;

#[path = "records/afterlight.rs"]
mod afterlight;

#[path = "records/recall.rs"]
mod recall;
