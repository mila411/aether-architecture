//! Claims about the finite set of published experiments. The causal
//! models, clock inputs and subprocesses also have separate live tests.
use super::{find, n, rows, Row};

macro_rules! table {
    ($file:literal) => {
        rows(include_str!(concat!(
            "../../../../docs/paradox/",
            $file,
            ".csv"
        )))
    };
}

#[test]
fn removing_restoring_force_is_distinct_from_enforcing_incompressibility() {
    let modes = table!("modes");
    let mode = |p, r, g| {
        find(
            &modes,
            &[
                ("n", "16"),
                ("ticks", "40"),
                ("polarisation", p),
                ("longitudinal_ratio", r),
                ("gravity", g),
            ],
        )
    };
    let still = mode("longitudinal", "0", "0");
    assert_eq!(still["first_zero"], "");
    assert_eq!(n(still, "amplitude_at_4"), 1.);
    assert!(n(still, "max_density") > n(still, "min_density"));
    let t = n(mode("transverse", "0", "0"), "first_zero");
    assert!((n(mode("longitudinal", "2", "0"), "first_zero") - 0.5 * t).abs() < 1e-4);
    let unstable = mode("longitudinal", "1", "4");
    assert!(n(unstable, "omega_squared") < 0. && n(unstable, "amplitude_at_4") > 6.);
    assert!(n(mode("transverse", "1", "4"), "amplitude_at_4").abs() <= 1.);
    let data = table!("gravity");
    assert_eq!(find(&data, &[("case", "literal")])["solvable"], "false");
    assert_eq!(n(find(&data, &[("case", "uniform")]), "removed_mean"), 0.25);
    for size in ["32", "64"] {
        let gap = |case| n(find(&data, &[("case", case), ("n", size)]), "gap_end");
        assert!(gap("off") - gap("contrast") > 0.03);
    }
    let a = find(&data, &[("case", "incompressible")]);
    assert_eq!(n(a, "max_density"), n(a, "min_density"));
}

#[test]
fn winding_and_wall_conditions_are_distinct_from_the_periodic_projection() {
    let pressure = table!("pressure");
    let p = find(
        &pressure,
        &[("case", "moving_disk"), ("n", "32"), ("constraint", "Both")],
    );
    assert!(n(p, "core_slip") > 0.9);
    assert!((n(p, "mean_x") - n(p, "far_speed")).abs() < 1e-12);
    assert!(pressure
        .iter()
        .all(|r| n(r, "field_change_after_second_projection") < 1e-11));
    let wall = table!("exterior");
    let at = |name| find(&wall, &[("case", name), ("radial_steps", "128")]);
    assert!(n(at("dipole"), "normal_slip") < 1e-13);
    assert!((n(at("dipole"), "tangent_slip") - 2f64.sqrt()).abs() < 1e-9);
    assert!(n(at("potential"), "curl_rms") < 3e-5 && n(at("potential"), "divergence_rms") > 0.4);
    assert!(n(at("stream"), "divergence_rms") < 3e-5 && n(at("stream"), "curl_rms") > 0.4);
    let flow = table!("wind");
    let w = |name| find(&flow, &[("n", "32"), ("case", name)]);
    assert!((n(w("moving"), "speed") + n(w("reverse"), "speed")).abs() < 1e-9);
    assert!(n(w("both"), "slip") > 0.1 && n(w("both"), "rejected") > 0.);
    assert!(n(w("strong"), "heat") > n(w("moving"), "heat"));
    let orbit = table!("orbit");
    let value = |f| find(&orbit, &[("v_over_c", "0.2"), ("entrained", f)]);
    assert!(n(value("0"), "quarter_turn_delay") > 0.04);
    assert_eq!(n(value("1"), "quarter_turn_delay"), 0.);
    assert!(n(value("1"), "aberration_error").abs() > 0.1);
}

#[test]
fn wavelength_dependence_separates_grid_and_memory_effects() {
    let colours = table!("colours");
    let c = |o| find(&colours, &[("omega", o), ("flow", "0.01")]);
    assert!(n(c("0.2"), "fresnel") > 0.45 && n(c("8"), "fresnel") < 0.001);
    assert!(n(c("8"), "measured_slope") > 0.99);
    let transport = table!("transport");
    assert!(transport.iter().all(|t| n(t, "error").abs() < 0.001));
    let ratio = |s| {
        n(
            find(
                &transport,
                &[
                    ("wind", "0.3"),
                    ("ticks", "64"),
                    ("n", s),
                    ("harmonic", "4"),
                ],
            ),
            "drag_ratio",
        )
    };
    assert!(ratio("16") < ratio("32") && ratio("32") < ratio("64"));
    let memory = table!("memory");
    assert_eq!(memory.len(), 36);
    for r in &memory {
        let (right, wrong) = if r["frame"] == "Fixed" {
            ("edge_error", "carried_error")
        } else {
            ("carried_error", "edge_error")
        };
        assert!(n(r, right) < 0.001);
        if n(r, "wind") == 0. {
            assert_eq!(n(r, right), n(r, wrong));
        } else {
            assert!(n(r, wrong) > 0.02);
        }
    }
}

#[test]
fn field_torque_and_contact_impulses_have_independent_checks() {
    let data = table!("torque");
    let row = |side, angle, v| find(&data, &[("n", side), ("angle_deg", angle), ("v_over_c", v)]);
    let mut earlier = 1.;
    for s in ["32", "64", "128"] {
        let a = row(s, "45", "0.2");
        let force = n(a, "total_torque");
        assert!(force > 0.002 && n(a, "force_norm") < 1e-12);
        assert!((force - n(row(s, "45", "-0.2"), "total_torque")).abs() < 1e-11);
        assert!((force + n(row(s, "-45", "0.2"), "total_torque")).abs() < 1e-11);
        for angle in ["0", "90"] {
            assert!(n(row(s, angle, "0.2"), "total_torque").abs() < 1e-12);
        }
        let gap = (n(a, "orbital_rate") / force - 1.).abs();
        assert!(gap < earlier);
        earlier = gap;
    }
    assert!(earlier < 0.01);
    let data = table!("contact");
    for arm in ["Mutual", "Clamped"] {
        let a = |shape, tick| {
            find(
                &data,
                &[
                    ("backing", arm),
                    ("case", shape),
                    ("ticks", tick),
                    ("n", "32"),
                ],
            )
        };
        assert_eq!(n(a("dark", "32"), "light"), 0.);
        assert!(n(a("induction", "32"), "light") > 0.0001);
        let one = a("both", "32");
        if arm == "Mutual" {
            assert!(n(one, "missing_x").abs() < 1e-12);
        } else {
            assert!(n(one, "missing_x").abs() > 0.03);
            assert!((n(one, "work") - n(one, "residual_without_work")).abs() < 2e-6);
        }
        assert!(n(a("both", "64"), "residual").abs() < 0.3 * n(one, "residual").abs());
    }
}

#[test]
fn increasing_the_mode_cutoff_only_cools_a_thermometer_that_can_exchange_heat() {
    let h = table!("heat");
    for r in &h {
        assert!(n(r, "energy_error").abs() < 1e-11 && n(r, "drift_rms") < 1e-12);
        assert!((n(r, "thermal_prediction") * (1. + n(r, "modes")) - 1.).abs() < 1e-9);
    }
    let mean = |tag: &str, size: &str| {
        let xs = h
            .iter()
            .filter(|r| r["case"] == tag && r["n"] == size)
            .collect::<Vec<_>>();
        xs.iter().map(|r| n(r, "thermometer_mean")).sum::<f64>() / xs.len() as f64
    };
    assert_eq!(mean("isolated", "32"), 1.);
    assert!((mean("local", "8") - mean("local", "32")).abs() < 1e-13);
    for tag in ["transverse", "both"] {
        for (x, y) in [("8", "16"), ("16", "32")] {
            let ratio = mean(tag, x) / mean(tag, y);
            assert!((3.5..4.5).contains(&ratio));
        }
    }
    let r = table!("recycle");
    let mut old = 1.;
    for s in ["16", "32", "64"] {
        let z = find(&r, &[("seed", "37"), ("ticks", s), ("flash", "0.002")]);
        assert_eq!(n(z, "changed_b"), 0.);
        assert!(n(z, "changed_a") > 40.);
        let residual = n(z, "closed_residual").abs();
        assert!(residual < 0.3 * old);
        old = residual;
    }
}

#[test]
fn a_local_standard_can_hide_the_wind_on_one_cone() {
    let data = table!("calibrate");
    let v = |stage| find(&data, &[("training_wind", "0.4"), ("stage", stage)]);
    assert!(n(v("bare"), "round_trip_gap") > 0.02);
    assert!(n(v("rod"), "round_trip_gap").abs() < 1e-13);
    assert!(n(v("rod_clock"), "one_way_error") > 0.09);
    assert!(n(v("local"), "one_way_error") < 1e-13);
    assert!(n(v("local"), "diagonal_error") < 1e-13);
    assert!(n(v("local"), "second_colour_error") > 0.02);
    assert!(n(v("local"), "rotated_wind_error") > 0.1);
    let classes = table!("classes");
    let c = |key| {
        n(
            find(&classes, &[("resolution", "0.0001"), ("instrument", key)]),
            "distinct",
        )
    };
    assert_eq!(c("round"), 9.);
    assert_eq!(c("calibrated"), 1.);
    for key in ["separated", "second_colour", "aberration", "winding"] {
        assert_eq!(c(key), 17.);
    }
}

#[test]
fn an_apparent_winding_time_need_not_be_a_period() {
    let c = table!("cycle");
    let time = |k, size, wind, amplitude, span| {
        find(
            &c,
            &[
                ("law", k),
                ("n", size),
                ("wind", wind),
                ("amplitude", amplitude),
                ("span", span),
                ("ticks", "32"),
            ],
        )
    };
    let winding = |u| n(time("elastic", "32", u, "0.000001", "8"), "asymmetry");
    assert!((winding("0.4") - 0.2).abs() < 0.001);
    assert!((winding("0.4") + winding("-0.4")).abs() < 1e-14);
    assert_eq!(time("joint", "16", "0.4", "0.002", "24")["asymmetry"], "");
    assert_eq!(
        time("carried", "16", "0.4", "0.000001", "8")["asymmetry"],
        ""
    );
    assert!(n(time("carried", "16", "0.4", "0.000001", "24"), "asymmetry") > 0.45);
    let events = table!("intervals");
    let lengths = |k: &str, steps: &str, direction: &str| {
        events
            .iter()
            .filter(|r| {
                r["law"] == k
                    && r["ticks"] == steps
                    && r["launch"] == direction
                    && !r["interval"].is_empty()
            })
            .map(|r| n(r, "interval"))
            .collect::<Vec<f64>>()
    };
    for direction in ["positive", "negative"] {
        let spread = |steps| {
            let a = lengths("elastic", steps, direction);
            assert!(a.len() >= 4);
            a.iter().copied().fold(0., f64::max) - a.iter().copied().fold(f64::INFINITY, f64::min)
        };
        assert!(spread("64") < 0.45 * spread("32"));
    }
    for steps in ["32", "64"] {
        let v = lengths("carried", steps, "positive");
        assert!(v[1] > 5. * v[0]);
    }
}

#[test]
fn absence_is_not_a_null_reading_and_a_mirror_is_not_a_reversal() {
    let log = table!("witness");
    let sample = |k| find(&log, &[("quantum", "0.00000001"), ("case", k)]);
    let a = sample("linear");
    assert_eq!(a["available"], "false");
    assert_eq!(a["different"], "");
    for k in ["same", "cross", "mirror", "dark"] {
        assert_eq!(n(sample(k), "compared"), 88.);
        assert_eq!(n(sample(k), "different"), 0.);
    }
    for k in [
        "angled",
        "half_step",
        "fine",
        "one_sided",
        "moving_memory",
        "memory_only",
    ] {
        assert!(n(sample(k), "different") >= 40.);
        assert_eq!(n(sample(k), "b_different"), 0.);
    }
    assert!(n(sample("split"), "b_different") > 20.);
    let table = table!("atlas");
    let row = |case, view| {
        find(
            &table,
            &[("case", case), ("sensor", view), ("quantum", "0.00000001")],
        )
    };
    for r in &table {
        assert_eq!(
            n(r, "correct") + n(r, "ties") + n(r, "wrong"),
            n(r, "queries")
        );
    }
    assert_eq!(n(row("cross", "both"), "templates"), 3.);
    assert_eq!(n(row("dark", "both"), "templates"), 1.);
    assert_eq!(n(row("dark", "orbit"), "templates"), 5.);
    assert_eq!(n(row("reflected", "both"), "wrong"), 4.);
    assert_eq!(n(row("events", "both"), "correct"), 5.);
    assert_eq!(n(row("bright", "both"), "correct"), 3.);
}

#[test]
fn global_constraints_affect_a_distant_receiver_before_an_ordinary_longitudinal_crossing() {
    let initial = table!("shadow");
    for r in &initial {
        assert!(n(r, "initial_gap_y") > n(r, "fast_distance"));
        assert!(n(r, "source_difference") < 1e-13);
        if r["case"] == "finite" {
            assert_eq!(n(r, "local_hand_gap"), 0.);
        }
        if r["case"] == "gravity" {
            assert!(n(r, "local_hand_gap") > 1e-7);
        }
    }
    let later = table!("pulse");
    for r in &later {
        assert_eq!(n(r, "before_bins"), 0.);
        if r["case"] == "rapid" {
            assert!(n(r, "reference_distance") > n(r, "minimum_gap"));
            assert!(n(r, "local_optical_gap") > 1e-9);
        } else {
            assert!(n(r, "reference_distance") < n(r, "minimum_gap"));
        }
        if matches!(r["case"], "pressure" | "combined" | "potential") {
            assert!(n(r, "lab_instant_vx_difference") < 1e-13);
            assert!(n(r, "lab_instant_vx_difference_x1") > 1e-6);
            assert!(n(r, "local_optical_gap") > 1e-11);
        }
        if r["case"] == "gravity" {
            assert_eq!(n(r, "lab_instant_vx_difference_x1"), 0.);
            assert!(n(r, "local_hand_gap") > 1e-10);
        }
        if matches!(r["case"], "finite" | "uniform") {
            assert_eq!(n(r, "local_optical_gap"), 0.);
            assert_eq!(n(r, "local_hand_gap"), 0.);
        }
    }
}

fn same(r: &Row) {
    assert_eq!(r["state_equal"], "true");
    assert_eq!(r["raw_dials_equal"], "true");
    assert_eq!(n(r, "compared"), 88.);
    assert_eq!(n(r, "different"), 0.);
}

#[test]
fn scaling_survives_a_moved_memory_and_a_process_boundary() {
    let data = table!("identity");
    for trial in ["original", "held_out", "refined", "carried"] {
        let case = |k| find(&data, &[("trial", trial), ("case", k)]);
        same(case("add_heat"));
        for k in ["mean_density", "initial_energy", "final_bath", "torque"] {
            assert!((n(case("add_heat"), k) / n(case("reference"), k) - 4.).abs() < 1e-8);
        }
        assert_eq!(n(case("triple"), "different"), 0.);
        assert!(n(case("external_flash_energy"), "different") > 0.);
        assert_eq!(n(case("external_flash_energy"), "remote_different"), 0.);
    }
    let peak = |key| {
        n(
            find(&data, &[("case", key), ("trial", "original")]),
            "maximum_bins",
        )
    };
    assert!(peak("rigidity_density") > peak("add_gravity"));
    assert!(peak("add_gravity") > peak("add_charge"));
    assert!(peak("add_charge") > 0.);
    let a = table!("schedule");
    assert_eq!(a.len(), 8);
    for r in &a {
        if matches!(r["case"], "same_events" | "rescaled") {
            same(r);
        } else {
            assert_eq!(r["raw_dials_equal"], "false");
            assert!(n(r, "different") > 0.);
        }
    }
}

#[test]
fn a_pressure_gradient_is_hidden_until_the_release_supplies_work() {
    let data = table!("release");
    for r in &data {
        assert_eq!(r["raw_equal_before"], "false");
        if matches!(r["constraint"], "Free" | "Potential") {
            assert!(n(r, "drive_work") > 0.005 && n(r, "different") > 0.);
            continue;
        }
        assert!(n(r, "velocity_gap_before") < 1e-12);
        assert!(n(r, "drive_work").abs() < 1e-12);
        if r["keep"] == "canonical" {
            assert!(n(r, "work_driven") > n(r, "work_reference") + 0.008);
            assert!(n(r, "velocity_gap_after") > 0.1);
            assert!(n(r, "different") > 0.);
        } else {
            assert!(n(r, "work_driven").abs() < 1e-12);
            assert_eq!(n(r, "different"), 0.);
        }
    }
}
