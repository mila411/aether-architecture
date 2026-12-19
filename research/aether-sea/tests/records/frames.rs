//! Predicates on finite sweeps, distinct from the live tests in strand.rs.
use super::{find, n, rows};
macro_rules! table {
    ($name:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/frames/",
            $name,
            ".csv"
        )))
    };
}

#[test]
fn a_leakage_can_reverse_with_the_wind_but_vanish_under_spatial_refinement() {
    let grid = table!("grid");
    let mut last = 1.;
    for side in ["16", "32", "64"] {
        let leakage = |m, u| {
            n(
                find(
                    &grid,
                    &[("case", "normal"), ("n", side), ("mx", m), ("across", u)],
                ),
                "asymmetry",
            )
        };
        let d = leakage("4", "0.4");
        assert!(d > 0. && d < 0.3 * last);
        assert!((d + leakage("4", "-0.4")).abs() < 1e-12);
        assert!(leakage("5", "0.4").abs() < 1e-12);
        last = d;
    }
    let at = |ticks| {
        find(
            &grid,
            &[("case", "time"), ("ticks", ticks), ("across", "0.4")],
        )
    };
    for (coarse, fine) in [("32", "64"), ("64", "128")] {
        assert!(n(at(fine), "minus_symbol").abs() < 0.35 * n(at(coarse), "minus_symbol").abs());
        assert!(n(at(fine), "asymmetry") > 0.004);
    }
    let mirror = find(
        &grid,
        &[("case", "rotate"), ("my", "-3"), ("across", "0.4")],
    );
    assert!((n(mirror, "asymmetry") + n(at("64"), "asymmetry")).abs() < 1e-12);
    for row in &grid {
        let x = n(row, "plus_turns");
        let y = n(row, "minus_turns");
        assert!((n(row, "asymmetry") - (y - x) / (x + y)).abs() < 1e-9);
    }
}

#[test]
fn moving_the_grid_can_invert_a_signal_but_relabelling_all_velocities_cannot() {
    let v = table!("slide");
    let d = |case, size, g| {
        n(
            find(&v, &[("case", case), ("n", size), ("grid", g)]),
            "asymmetry",
        )
    };
    assert!(d("wind", "16", "-0.4") < 0.);
    assert!(d("wind", "16", "0.4") > 0.24);
    for size in ["16", "32", "64"] {
        assert_eq!(d("relabel", size, "0"), d("wind", size, "0.4"));
        assert_eq!(d("riding", size, "0"), d("still", size, "-0.4"));
    }
    assert!(d("still", "64", "-0.4").abs() < 0.009);
    assert!(d("wind", "64", "-0.4") > 0.18);
}

#[test]
fn the_same_meetings_reproduce_the_signal_without_a_worklist() {
    let order = table!("order");
    let baseline = find(&order, &[("case", "front")]);
    for k in ["back", "shuffled"] {
        let a = find(&order, &[("case", k)]);
        assert_eq!(a["raw_equal"], "true");
        assert_ne!(a["events"], baseline["events"]);
        assert!(n(a, "age_spread") > 0. && n(a, "regressions") > 0.);
    }
    let altered = find(&order, &[("case", "other_schedule")]);
    assert!(n(altered, "changed") > 180.);
    let ride = find(&order, &[("case", "moving_observer")]);
    assert_eq!(n(ride, "changed"), 0.);
    let rows = table!("relays");
    assert_eq!(rows.len(), 12);
    for r in rows {
        assert_eq!(r["raw_equal"], "true");
        assert_eq!(n(&r, "changed"), 0.);
    }
}

#[test]
fn irregular_particles_preserve_relative_flow_and_allow_real_deformation() {
    let data = table!("free");
    for a in &data {
        assert!(n(a, "momentum_error").abs() < 1e-11);
        assert!(n(a, "meeting_error") < 1e-10 && n(a, "age_spread") > 0.);
        if a["case"] == "dark" {
            assert_eq!(a["asymmetry"], "");
            assert_eq!(a["minus_limit"], "");
        }
    }
    let value = |s, case, u| find(&data, &[("n", s), ("case", case), ("wind", u)]);
    for size in ["16", "32", "64", "128"] {
        for (b, u) in [("relabel", "0"), ("riding", "0.4")] {
            let wind = if b == "riding" { "0" } else { "0.4" };
            assert!(
                (n(value(size, b, u), "asymmetry")
                    - n(value(size, "irregular", wind), "asymmetry"))
                .abs()
                    < 1e-11
            );
        }
    }
    assert!(n(value("64", "pressure", "0.4"), "max_strain") > 0.0005);
    assert!(n(value("64", "irregular", "0.4"), "max_strain") < 1e-10);
    let samples = table!("ensemble");
    for (side, max) in [("16", 0.001), ("32", 0.0002), ("64", 0.00004)] {
        let runs = samples
            .iter()
            .filter(|a| a["n"] == side)
            .collect::<Vec<_>>();
        assert_eq!(runs.len(), 8);
        assert!(runs
            .iter()
            .all(|r| n(r, "still").abs() < max && n(r, "odd_error").abs() < 0.002));
    }
}

#[test]
fn memory_creates_an_extra_timescale_even_without_spatial_discretization() {
    let smooth = table!("continuous");
    let at = |law| {
        find(
            &smooth,
            &[
                ("law", law),
                ("per_turn", "2048"),
                ("mode", "1"),
                ("wind", "0.4"),
                ("observer", "0"),
            ],
        )
    };
    assert!((n(at("Elastic"), "asymmetry") - 0.2).abs() < 1e-8);
    assert!(n(at("Memory"), "asymmetry") > 0.49);
    assert!(n(at("Preloaded"), "asymmetry") < 0.21);
    let crossings = table!("recurrence");
    for s in ["0", "16", "32", "64", "128"] {
        let point = |i| {
            find(
                &crossings,
                &[
                    ("law", "memory"),
                    ("n", s),
                    ("launch", "plus"),
                    ("crossing", i),
                ],
            )
        };
        assert!(n(point("3"), "interval") > 5. * n(point("2"), "interval"));
    }
    for r in crossings {
        if r["n"] == "128" && r["law"] == "memory" {
            assert!(n(&r, "delta_continuous").abs() < 0.001);
        }
    }
}

#[test]
fn an_energy_measurement_needs_a_section_even_when_a_dial_does_not() {
    let data = table!("balance");
    for k in ["elastic", "memory"] {
        let mut error = 1.;
        for t in ["64", "128", "256", "512"] {
            let cut = |order| {
                find(
                    &data,
                    &[
                        ("law", k),
                        ("ticks", t),
                        ("cadence", "local"),
                        ("order", order),
                    ],
                )
            };
            let (x, y) = (cut("Front"), cut("Back"));
            assert!(n(x, "residual").abs() < error);
            assert!((n(x, "residual") - n(y, "residual")).abs() < 1e-14);
            assert!((n(x, "mixed_residual") - n(y, "mixed_residual")).abs() > 1e-7);
            assert!(n(x, "momentum_error").abs() < 1e-12);
            error = n(x, "residual").abs();
        }
    }
}

#[test]
fn transferred_two_clock_calibration_is_not_a_universal_motion_detector() {
    let data = table!("body");
    let at = |c| find(&data, &[("case", c), ("wind", "0.25")]);
    for r in &data {
        if matches!(r["case"], "quarter" | "whole_cell") {
            assert_eq!(n(r, "same_wind_changed"), 0.);
        }
    }
    let energy = n(at("training"), "flash_energy");
    for case in ["translate", "tilt", "fine"] {
        let name = format!("{case}_matched");
        let matched = find(&data, &[("case", name.as_str()), ("wind", "0.25")]);
        assert!(n(at(case), "flash_energy") > 1.009 * energy);
        assert_eq!(n(matched, "flash_energy"), energy);
        assert_eq!(n(matched, "prediction"), -0.25);
        assert!(n(matched, "same_wind_max_bins") > n(matched, "opposite_max_bins"));
    }
    for case in ["time", "audit_211", "audit_37", "peers_211"] {
        assert_eq!(at(case)["correct"], "true");
    }
    for case in ["fine", "translate", "tilt", "carried"] {
        assert_eq!(n(at(case), "prediction"), -0.25);
        assert!(n(at(case), "opposite_changed") > 40.);
        assert_eq!(n(at(case), "remote_changed"), 0.);
    }
    assert_eq!(n(at("normal"), "opposite_changed"), 0.);
    assert_eq!(at("linear")["available"], "false");
    assert_eq!(at("linear")["opposite_changed"], "");
}

#[test]
fn display_samples_do_not_supply_the_numerical_measurements() {
    let fields = table!("surface");
    for record in &fields {
        let bytes = record["velocity"].as_bytes();
        assert_eq!(bytes.len(), 2048);
        assert!(bytes.iter().all(u8::is_ascii_hexdigit));
        if record["step"] == "0" {
            let changed = bytes.chunks_exact(2).filter(|x| *x != b"80").count();
            assert_eq!(
                changed,
                if record["case"] == "pressure" {
                    960
                } else {
                    12
                }
            );
        }
    }
    let widths = table!("strips");
    assert_eq!(widths.len(), 36 * 129);
    for s in widths {
        assert_eq!(s["strip"].len(), 2 * n(&s, "n") as usize);
    }
    let grains = table!("grains");
    assert_eq!(grains.len(), 65 * 32);
    for row in grains.chunks_exact(32) {
        assert!(row.iter().all(|v| v["turn"] == row[0]["turn"]));
        if row[0]["frame"] != "0" {
            assert!(row.iter().any(|p| p["age"] != row[0]["age"]));
        }
    }
    assert_eq!(table!("signals").len(), 5 * 513);
}

#[test]
fn compatible_rates_and_incompatible_rates_can_both_look_like_wind() {
    let records = table!("clocks");
    for r in &records {
        if !r["age_bound"].is_empty() {
            let b = n(r, "bias").abs();
            let limit = (1. - b * b) / (2. * b * n(r, "ticks"));
            assert!((n(r, "age_bound") / limit - 1.).abs() < 1e-9);
            assert!(n(r, "max_age") <= limit);
        } else {
            assert!(n(r, "log_ratio").abs() < 1e-14);
            assert_eq!(r["stalled_plus"], "false");
        }
        if r["stalled_plus"] == "true" {
            assert_eq!(r["stalled_minus"], "true");
            assert_eq!(r["events_plus"], r["events_minus"]);
            assert_eq!(
                r["waiting_right"],
                if n(r, "bias") > 0. { r["n"] } else { "0" }
            );
        }
        assert!(n(r, "momentum_error").abs() < 1e-11);
    }
    let run = |pattern, bias, window, wind, order| {
        find(
            &records,
            &[
                ("pattern", pattern),
                ("bias", bias),
                ("window", window),
                ("wind", wind),
                ("order", order),
                ("n", "32"),
                ("ticks", "64"),
                ("schedule", "211"),
            ],
        )
    };
    let at = |pattern, bias| run(pattern, bias, "2", "0.4", "front");
    let x = at("aligned", "0.0002");
    assert_eq!(x["stalled_plus"], "true");
    assert!((0.18..0.2).contains(&n(x, "asymmetry")));
    for order in ["back", "shuffled"] {
        let b = run("aligned", "0.0002", "2", "0.4", order);
        for key in ["asymmetry", "events_plus", "turns_plus", "max_age"] {
            assert_eq!(x[key], b[key]);
        }
    }
    for pattern in ["alternating", "halves"] {
        assert_eq!(at(pattern, "0.0002")["stalled_plus"], "false");
    }
    for bias in ["-0.0002", "0.0002"] {
        let calm = run("aligned", bias, "2", "0", "front");
        assert!(n(calm, "asymmetry") * n(calm, "bias") < -1.8e-6);
    }
    let short = at("aligned", "0.00002");
    let long = run("aligned", "0.00002", "64", "0.4", "front");
    assert_eq!(short["asymmetry"], long["asymmetry"]);
    assert_eq!(short["stalled_plus"], "false");
    assert_eq!(long["stalled_plus"], "true");
    assert!(n(long, "turns_plus") > 16.);
}

#[test]
fn the_waiting_graph_predicts_every_reported_stall() {
    let film = table!("waits");
    let records = table!("clocks");
    let mut endings = 0;
    for row in film {
        let choices = row["choices"].as_bytes();
        assert_eq!(choices.len(), 32);
        assert!(choices.iter().all(|&x| x == b'R' || x == b'L'));
        let pairs = (0..32)
            .filter(|&i| choices[i] == b'R' && choices[(i + 1) % 32] == b'L')
            .count();
        assert_eq!(pairs.to_string(), row["ready"]);
        assert_eq!(
            row["choices"].matches('R').count().to_string(),
            row["right"]
        );
        if row["final"] == "true" {
            let end = find(
                &records,
                &[
                    ("pattern", row["pattern"]),
                    ("bias", row["bias"]),
                    ("schedule", row["schedule"]),
                    ("order", "front"),
                    ("n", "32"),
                    ("ticks", "64"),
                    ("wind", "0.4"),
                    ("window", if row["bias"] == "0.00002" { "64" } else { "2" }),
                ],
            );
            assert_eq!(row["events"], end["events_plus"]);
            assert_eq!(row["turn"], end["turns_plus"]);
            assert_eq!(pairs == 0, end["stalled_plus"] == "true");
            endings += 1;
        } else {
            assert!(pairs > 0);
        }
    }
    assert_eq!(endings, 7);
}
