use aether_optics::{Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a:.14e} vs {b:.14e} at {tol:e}");
}

fn base(dt: f64) -> ElasticSheet<1> {
    ElasticSheet::uniform(5, 4, Material::REFERENCE, dt)
        .unwrap()
        .with_dissipation(Dissipation {
            absorption_rate: 1.,
            ..Default::default()
        })
        .unwrap()
}

// Heat via uniform optical motion. Its residual has no elastic gradients.
// Extracting it after two time units leaves a stationary isothermal sheet.
fn warm(dt: f64) -> (ElasticSheet<1>, f64) {
    let mut s = base(dt);
    s.kick_profile(|_| [0.8]).unwrap();
    for _ in 0..(2. / dt).round() as usize {
        s.advance().unwrap();
    }
    s.absorb_light().unwrap();
    let rise = 0.32 * (1. - (-4_f64).exp());
    close(s.balance().thermal, 12. * rise, 1e-13);
    (s, rise)
}

#[test]
fn exact_newton_cooling_and_exchange_close_the_open_energy_budget() {
    let (s, rise) = warm(0.1);
    let start = s.balance();
    let mut s = s
        .with_heat_bath(HeatBath {
            surface: 0.25,
            ..Default::default()
        })
        .unwrap();
    let mut previous = start;
    for i in 1..=120 {
        s.advance().unwrap();
        let expected = rise * (-0.025 * i as f64).exp();
        for (x, y) in [(0, 0), (2, 1), (4, 3)] {
            close(
                s.thermal_node(x, y).unwrap().temperature_rise(),
                expected,
                1e-13,
            );
        }
        let b = s.balance();
        assert!(b.energy() < previous.energy() && b.entropy_change() < previous.entropy_change());
        assert!(b.total_entropy_change() > previous.total_entropy_change());
        assert!(b.availability() < previous.availability());
        assert_eq!(b.generated, start.generated);
        assert_eq!(b.exchange.from_bath, 0.);
        close(b.exchange.to_bath, 12. * (rise - expected), 2e-13);
        close(b.accounted_energy(), start.energy(), 2e-13);
        close(
            b.accounted_energy() - b.total_entropy_change(),
            b.availability(),
            2e-13,
        );
        previous = b;
    }
}

#[test]
fn an_insulated_interior_never_exchanges_heat_directly_with_the_rim() {
    let (s, rise) = warm(0.1);
    let mut s = s
        .with_heat_bath(HeatBath {
            edge: 0.2,
            ..Default::default()
        })
        .unwrap();
    for _ in 0..10 {
        s.advance().unwrap();
    }
    let mut released = 0.;
    for y in 0..4 {
        for x in 0..5 {
            let p = s.thermal_node(x, y).unwrap();
            // Each boundary node has two adjacent half-edges, corners included.
            let h = if x == 0 || x == 4 || y == 0 || y == 3 {
                0.2
            } else {
                0.
            };
            let expected = rise * (-h / p.capacity).exp();
            close(p.temperature_rise(), expected, 1e-13);
            close(s.bath_power(x, y).unwrap(), h * expected, 1e-13);
            released += p.capacity * (rise - expected);
        }
    }
    close(s.balance().exchange.net(), released, 1e-13);
}

#[test]
fn radiation_converges_to_the_separable_fourth_power_solution() {
    // dT/dt = -r (T^4 - 1) at unit heat capacity per area.
    let primitive = |t: f64| 0.25 * ((t - 1.) / (t + 1.)).ln() - 0.5 * t.atan();
    let run = |dt| {
        let (s, rise) = warm(dt);
        let mut s = s
            .with_heat_bath(HeatBath {
                radiation: 0.17,
                ..Default::default()
            })
            .unwrap();
        let initial = s.balance().energy();
        for _ in 0..(2. / dt).round() as usize {
            s.advance().unwrap();
        }
        let end = 1. + s.thermal_node(1, 1).unwrap().temperature_rise();
        assert!(end > 1. && end < 1. + rise);
        close(s.balance().accounted_energy(), initial, 1e-13);
        (primitive(end) - primitive(1. + rise) + 0.34).abs()
    };
    let [a, b, c] = [0.1, 0.05, 0.025].map(run);
    println!("radiation errors {a:e} {b:e} {c:e}");
    for ratio in [a / b, b / c] {
        assert!((3.6..4.4).contains(&ratio));
    }
}

#[test]
fn periodic_optical_work_approaches_a_periodic_thermal_balance() {
    // Per unit area the optical energy K decays as exp(-2t). Its loss
    // heats the sheet while Q decays at rate 0.4. Sample before each kick.
    let run = |dt| {
        let mut s = base(dt)
            .with_heat_bath(HeatBath {
                surface: 0.4,
                ..Default::default()
            })
            .unwrap();
        let work = 0.02;
        let mut last = 0.;
        for round in 1..=64 {
            let v = s.at([2., 1.]).unwrap().light_rate[0];
            let dv = (v * v + 2. * work).sqrt() - v;
            s.kick_profile(|_| [dv]).unwrap();
            for _ in 0..(1. / dt).round() as usize {
                s.advance().unwrap();
            }
            let b = s.balance();
            close(b.accounted_energy(), 12. * work * round as f64, 1e-11);
            if round == 64 {
                close(b.exchange.net() - last, 12. * work, 1e-10);
            }
            last = b.exchange.net();
        }
        let a = (-0.4_f64).exp();
        let b = (-2_f64).exp();
        let target = work / (1. - b) * 2. / (2. - 0.4) * (a - b) / (1. - a);
        let rise = s.thermal_node(1, 1).unwrap().temperature_rise();
        println!("periodic dt={dt} measured={rise:.10} exact={target:.10}");
        (rise - target).abs()
    };
    let [a, b, c] = [0.1, 0.05, 0.025].map(run);
    assert!((3.9..4.1).contains(&(a / b)) && (3.9..4.1).contains(&(b / c)));
}

#[test]
fn a_cold_adiabatic_region_receives_energy_and_relaxes_without_overshoot() {
    let mut s = base(0.05)
        .with_thermal_feedback(ThermalFeedback {
            modulus_slope: -0.7,
            ..Default::default()
        })
        .unwrap();
    s.pluck([2., 2.], [0.2]).unwrap();
    assert!(s.balance().thermal < 0.);
    let before = s.balance();
    let mut s = s
        .with_heat_bath(HeatBath {
            surface: 1e6,
            radiation: 1e6,
            edge: 1e6,
        })
        .unwrap();
    assert!(s.bath_power(2, 2).unwrap() < 0.);
    s.advance().unwrap();
    let b = s.balance();
    assert!(b.exchange.from_bath > 0.);
    assert!(b.total_entropy_change() >= before.total_entropy_change());
    close(b.thermal, 0., 1e-14);
    assert!(b.generated.total() < b.exchange.from_bath);
}

#[test]
fn the_bath_and_material_commit_together_including_after_a_failed_step() {
    let mut s = base(0.05)
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.08,
            modulus_slope: 1.,
            viscosity_slope: 0.7,
        })
        .unwrap()
        .with_heat_bath(HeatBath {
            surface: 0.18,
            edge: 0.05,
            radiation: 0.01,
        })
        .unwrap();
    s.pluck([1., 1.], [0.2]).unwrap();
    for _ in 0..10 {
        s.advance().unwrap();
    }
    let mut other = s.clone();
    let point = s.node_position(2, 1).unwrap();
    s.impulse(point, [0., 0.], [80.]).unwrap();
    let b = s.balance();
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 10);
    assert_eq!(s.balance(), b);
    s.impulse(point, [0., 0.], [-80.]).unwrap();
    s.advance().unwrap();
    other.advance().unwrap();
    close(
        s.balance().exchange.net(),
        other.balance().exchange.net(),
        1e-12,
    );
    close(s.balance().energy(), other.balance().energy(), 1e-12);
    let before = s.balance();
    let extracted = s.absorb_light().unwrap();
    assert_eq!(s.balance().exchange, before.exchange);
    close(
        before.accounted_energy(),
        s.balance().accounted_energy() + extracted,
        1e-12,
    );
}

#[test]
fn disabled_exchange_is_identical_and_invalid_contacts_are_rejected() {
    let bath = HeatBath {
        surface: 0.02,
        edge: 0.1,
        radiation: 0.01,
    };
    assert!(ElasticSheet::<1>::uniform(3, 3, Material::REFERENCE, 0.05)
        .unwrap()
        .with_heat_bath(bath)
        .is_err());
    assert!(base(0.05)
        .with_heat_bath(bath)
        .unwrap()
        .with_heat_bath(bath)
        .is_err());
    for p in [
        HeatBath { edge: -1., ..bath },
        HeatBath {
            radiation: f64::NAN,
            ..bath
        },
        HeatBath {
            surface: f64::INFINITY,
            ..bath
        },
    ] {
        assert!(base(0.05).with_heat_bath(p).is_err());
    }
    assert!(ElasticSheet::<1>::uniform(3, 3, Material::REFERENCE, 0.05)
        .unwrap()
        .bath_power(1, 1)
        .is_none());
    let mut a = base(0.05);
    assert_eq!(a.bath_power(1, 1), Some(0.));
    assert_eq!(a.bath_power(5, 1), None);
    a.pluck([1., 1.], [0.2]).unwrap();
    let mut b = a.clone().with_heat_bath(HeatBath::default()).unwrap();
    for _ in 0..20 {
        a.advance().unwrap();
        b.advance().unwrap();
        assert_eq!(a.balance(), b.balance());
    }
}

#[test]
fn repeated_fixed_work_accounts_for_constructive_and_destructive_overlap() {
    let mut s = base(0.05);
    let profile = |[x, y]: [usize; 2]| (x + y) as f64 - 3.;
    let mut multipliers = Vec::new();
    for sign in [1., 1., -1.] {
        let before = s.balance().energy();
        let gain = s.kick_with_work(0, 0.25, |n| sign * profile(n)).unwrap();
        multipliers.push(gain);
        close(s.balance().energy() - before, 0.25, 1e-13);
    }
    assert!(multipliers[1] < multipliers[0] && multipliers[2] > multipliers[0]);
    let before = s.balance();
    assert!(s.kick_with_work(1, 0.25, profile).is_err());
    assert!(s.kick_with_work(0, 0.25, |_| 0.).is_err());
    assert!(s.kick_with_work(0, f64::INFINITY, profile).is_err());
    assert!(s.kick_with_work(0, 0.25, |_| f64::NAN).is_err());
    assert!(s.kick_with_work(0, 1e-30, profile).is_err());
    assert_eq!(s.balance(), before);
}

#[test]
fn surface_heat_loss_is_weighted_by_area_and_local_heat_capacity() {
    let mut s = ElasticSheet::<1>::from_fn(5, 4, 1., 0.05, |x, _| {
        Material::new(if x < 2 { 1. } else { 2. }, 1.).unwrap()
    })
    .unwrap()
    .with_dissipation_fn(|x, _| Dissipation {
        absorption_rate: 1.,
        specific_heat: if x < 2 { 0.5 } else { 2. },
        ..Default::default()
    })
    .unwrap();
    s.kick_profile(|_| [0.4]).unwrap();
    for _ in 0..40 {
        s.advance().unwrap();
    }
    s.absorb_light().unwrap();
    let initial = s.balance().energy();
    let rise = |s: &ElasticSheet<1>, x| s.thermal_node(x, 1).unwrap().temperature_rise();
    let a = rise(&s, 1);
    let b = rise(&s, 3);
    let mut s = s
        .with_heat_bath(HeatBath {
            surface: 0.25,
            ..Default::default()
        })
        .unwrap();
    for _ in 0..40 {
        s.advance().unwrap();
    }
    close(rise(&s, 1) / a, (-1_f64).exp(), 2e-13);
    close(rise(&s, 3) / b, (-0.125_f64).exp(), 2e-13);
    close(s.balance().accounted_energy(), initial, 1e-13);
}

#[test]
fn after_a_pulse_conduction_reaches_the_rim_and_restores_the_material() {
    let mut s = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.04)
        .unwrap()
        .with_dissipation(Dissipation {
            absorption_rate: 0.4,
            conductivity: 0.3,
            optical_relaxation_time: 0.5,
            ..Dissipation::viscous(0.35)
        })
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.05,
            modulus_slope: 0.8,
            viscosity_slope: 1.25,
        })
        .unwrap()
        .with_heat_bath(HeatBath {
            edge: 0.35,
            radiation: 0.005,
            ..Default::default()
        })
        .unwrap();
    s.kick_with_work(0, 0.1, |[x, y]| if x == 2 && y == 2 { 1. } else { 0. })
        .unwrap();
    let mut previous = s.balance();
    for i in 1..=1600 {
        s.advance().unwrap();
        let b = s.balance();
        assert!(b.total_entropy_change() + 1e-13 >= previous.total_entropy_change());
        assert!(b.exchange.net() <= 0.1005);
        close(b.accounted_energy(), 0.1, 5e-4);
        if i == 25 {
            let p = s.at([2., 2.]).unwrap();
            assert!(p.element_temperature_rise > 1e-3);
            assert!(p.dissipation.optical_viscosity > 0.35);
        }
        previous = b;
    }
    let p = s.at([2., 2.]).unwrap();
    println!("after cooling {p:?} exchange={:?}", s.balance().exchange);
    close(p.temperature_rise, 0., 1e-6);
    close(p.material.density(), 1., 1e-5);
    close(p.material.shear_modulus(), 1., 1e-6);
    close(p.dissipation.optical_viscosity, 0.35, 1e-6);
    close(p.dissipation.optical_relaxation_time, 0.5, 1e-6);
    assert!(s.balance().generated.relaxation > 0.);
    assert!(s.balance().exchange.to_bath > 0.099);
}

#[test]
fn local_bath_power_sums_the_faces_rim_and_radiation_without_advancing() {
    let (s, rise) = warm(0.1);
    let s = s
        .with_heat_bath(HeatBath {
            surface: 0.04,
            edge: 0.1,
            radiation: 0.025,
        })
        .unwrap();
    let start = s.balance();
    let mut power = 0.;
    for y in 0..4 {
        for x in 0..5 {
            power += s.bath_power(x, y).unwrap();
        }
    }
    // Reference area 4*3, rim length 2*(4+3).
    let expected = (12. * 0.04 + 14. * 0.1) * rise + 12. * 0.025 * ((1. + rise).powi(4) - 1.);
    close(power, expected, 1e-13);
    assert_eq!(s.balance(), start);
    assert_eq!(s.bath_power(0, 4), None);
}
