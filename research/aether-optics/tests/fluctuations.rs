use aether_optics::{
    Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback, ThermalFluctuations, Wind,
};

const NOISE: ThermalFluctuations = ThermalFluctuations {
    boltzmann: 0.0001,
    seed: 77,
};

fn base() -> ElasticSheet<2> {
    ElasticSheet::uniform(5, 4, Material::REFERENCE, 0.04).unwrap()
}

fn coupled() -> ElasticSheet<2> {
    ElasticSheet::from_fn(5, 4, 1., 0.04, |x, y| {
        Material::new(1. + 0.2 * x as f64, 1. + 0.1 * y as f64).unwrap()
    })
    .unwrap()
    .with_dissipation_fn(|x, _| Dissipation {
        specific_heat: 0.3 + x as f64 * 0.2,
        conductivity: 0.08,
        absorption_rate: 0.2,
        optical_viscosity: 0.08,
        optical_relaxation_time: 0.5,
        shear_viscosity: 0.14,
        bulk_viscosity: 0.11,
    })
    .unwrap()
    .with_thermal_feedback(ThermalFeedback {
        expansion: 0.04,
        modulus_slope: 1.3,
        viscosity_slope: -0.9,
    })
    .unwrap()
    .with_heat_bath(HeatBath {
        surface: 0.04,
        edge: 0.01,
        radiation: 0.003,
    })
    .unwrap()
}

fn close(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() < tol, "{x} vs {y}");
}

#[test]
fn a_warm_dark_sheet_moves_without_producing_light_or_net_momentum() {
    let mut s = base()
        .with_dissipation(Dissipation {
            specific_heat: 0.25,
            conductivity: 0.08,
            ..Dissipation::viscous(0.2)
        })
        .unwrap()
        .with_thermal_fluctuations(NOISE)
        .unwrap();
    let mut different = base()
        .with_dissipation(Dissipation {
            specific_heat: 0.25,
            conductivity: 0.08,
            ..Dissipation::viscous(0.2)
        })
        .unwrap()
        .with_thermal_fluctuations(ThermalFluctuations { seed: 78, ..NOISE })
        .unwrap();
    let mut copy = s.clone();
    for tick in 1..=50 {
        s.advance().unwrap();
        copy.advance().unwrap();
        different.advance().unwrap();
        let b = s.balance();
        assert_eq!(b, copy.balance());
        assert_ne!(b.kinetic, different.balance().kinetic);
        assert!(b.kinetic > 0. && b.thermal < 0. && b.strain > 0.);
        assert_eq!(b.optical, 0.);
        assert_eq!(b.generated.optical(), 0.);
        assert_eq!(b.fluctuations.proposals, tick * 24 * 3 * 2);
        assert!(b.generated.mechanical() > 0. && b.fluctuations.to_motion > 0.);
        close(b.net_heating(), b.thermal, 2e-14);
        close(b.momentum[0], 0., 1e-14);
        close(b.momentum[1], 0., 1e-14);
        close(b.angular_momentum, 0., 1e-13);
        close(b.energy(), 0., 3e-5);
        let point = s.at([2., 1.5]).unwrap();
        assert_eq!(point.light_rate, [0.; 2]);
        assert_eq!(point.light, [0.; 2]);
    }
}

#[test]
fn a_moving_inhomogeneous_sheet_balances_heat_motion_memory_and_bath() {
    let mut s = coupled().with_thermal_fluctuations(NOISE).unwrap();
    s.boost(Wind::new(0.012, -0.021).unwrap()).unwrap();
    s.impulse([2., 1.], [0.025, -0.014], [0.03, -0.04]).unwrap();
    s.pluck([1., 2.], [0.01, 0.02]).unwrap();
    let before = s.balance();
    for _ in 0..100 {
        s.advance().unwrap();
        let b = s.balance();
        close(b.momentum[0], before.momentum[0], 1e-13);
        close(b.momentum[1], before.momentum[1], 1e-13);
        close(b.angular_momentum, before.angular_momentum, 2e-13);
        close(b.accounted_energy(), before.accounted_energy(), 3e-5);
        close(
            b.accounted_energy() - b.total_entropy_change(),
            b.availability(),
            1e-14,
        );
    }
    let before = s.balance();
    assert!(
        before.generated.relaxation > 0.
            && before.exchange.from_bath > 0.
            && before.exchange.to_bath > 0.
    );
    assert!(before.generated.absorption > 0. && before.fluctuations.to_motion > 0.);
    assert!(s.signal_speed_bound().is_infinite());
    let removed = s.absorb_light().unwrap();
    let after = s.balance();
    assert_eq!(before.fluctuations, after.fluctuations);
    close(before.energy() - after.energy(), removed, 1e-14);
    s.advance().unwrap();
    assert_eq!(s.balance().optical, 0.);
}

#[test]
fn zero_strength_and_inactive_channels_match_the_deterministic_path() {
    let optical = base()
        .with_dissipation(Dissipation {
            optical_viscosity: 0.1,
            absorption_rate: 0.2,
            ..Default::default()
        })
        .unwrap();
    for (original, noise) in [
        (coupled(), ThermalFluctuations::default()),
        (optical, NOISE),
    ] {
        let mut control = original.clone();
        let mut s = original.with_thermal_fluctuations(noise).unwrap();
        for sheet in [&mut s, &mut control] {
            sheet
                .impulse([2., 1.], [0.03, -0.04], [0.12, 0.01])
                .unwrap();
        }
        for _ in 0..12 {
            s.advance().unwrap();
            control.advance().unwrap();
            assert_eq!(s.balance(), control.balance());
            assert_eq!(s.at([2., 1.]), control.at([2., 1.]));
        }
        assert!(s.signal_speed_bound().is_finite());
    }
}

#[test]
fn shear_and_bulk_act_only_where_configured() {
    for (shear, bulk, rows) in [(0.2, 0., 2), (0., 0.2, 1)] {
        let mut s = base()
            .with_dissipation_fn(|x, y| {
                if (x, y) == (0, 0) {
                    Dissipation {
                        shear_viscosity: shear,
                        bulk_viscosity: bulk,
                        ..Default::default()
                    }
                } else {
                    Dissipation::default()
                }
            })
            .unwrap()
            .with_thermal_fluctuations(NOISE)
            .unwrap();
        s.advance().unwrap();
        let b = s.balance();
        assert_eq!(b.fluctuations.proposals, 2 * 2 * rows);
        assert_eq!(s.thermal_node(3, 2).unwrap().energy, 0.);
        assert!(b.fluctuations.to_motion > 0.);
        if shear == 0. {
            assert_eq!(b.generated.shear, 0.);
        }
        if bulk == 0. {
            assert_eq!(b.generated.bulk, 0.);
        }
        close(b.net_heating(), b.thermal, 1e-16);
    }
}

#[test]
fn rejects_invalid_parameters_and_out_of_budget_moves() {
    assert!(base().with_thermal_fluctuations(NOISE).is_err());
    for k in [-1., f64::INFINITY, f64::NAN, f64::from_bits(1)] {
        assert!(coupled()
            .with_thermal_fluctuations(ThermalFluctuations {
                boltzmann: k,
                ..NOISE
            })
            .is_err());
    }
    let s = coupled().with_thermal_fluctuations(NOISE).unwrap();
    assert!(s.with_thermal_fluctuations(NOISE).is_err());
    let mut tiny = base()
        .with_dissipation(Dissipation {
            specific_heat: 1e-8,
            ..Dissipation::viscous(0.3)
        })
        .unwrap()
        .with_thermal_fluctuations(NOISE)
        .unwrap();
    for _ in 0..5 {
        tiny.advance().unwrap();
        let f = tiny.balance().fluctuations;
        assert!(f.exhausted > 0 && f.exhausted <= f.rejected && f.rejected <= f.proposals);
        for y in 0..4 {
            for x in 0..5 {
                assert!(tiny.thermal_node(x, y).unwrap().temperature_rise() > -1.);
            }
        }
    }
}

#[test]
fn two_stage_reduces_the_small_signal_energy_error_and_preserves_the_clock() {
    let cold = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.08).unwrap();
    let run = |mut sheet: ElasticSheet<1>| {
        sheet.impulse([2., 2.], [0., 0.], [1e-5]).unwrap();
        let start = sheet.balance().energy();
        let mut worst = 0_f64;
        for tick in 1..=48 {
            sheet.advance().unwrap();
            assert_eq!(sheet.tick(), tick);
            worst = worst.max((sheet.balance().energy() / start - 1.).abs());
        }
        worst
    };
    let verlet = run(cold.clone());
    let staged = run(cold.with_two_stage_integrator().unwrap());
    eprintln!("linear peak relative energy errors: Verlet {verlet}, two stage {staged}");
    assert!(verlet > 1e-4 && staged < 0.01 * verlet);
}

#[test]
fn two_stage_preserves_entropy_and_keeps_the_same_number_of_stress_draws() {
    let mut s = base()
        .with_two_stage_integrator()
        .unwrap()
        .with_dissipation(Dissipation::default())
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.08,
            modulus_slope: 1.5,
            viscosity_slope: 0.8,
        })
        .unwrap();
    s.pluck([2., 2.], [0.1, -0.05]).unwrap();
    s.impulse([2., 1.], [0.08, 0.04], [0.01, -0.02]).unwrap();
    let start = s.balance();
    for _ in 0..60 {
        s.advance().unwrap();
        let b = s.balance();
        close(b.entropy_change(), start.entropy_change(), 1e-14);
        close(b.energy(), start.energy(), 5e-6);
        close(b.angular_momentum, start.angular_momentum, 1e-14);
    }
    let mut a = coupled().with_thermal_fluctuations(NOISE).unwrap();
    let mut b = a.clone().with_two_stage_integrator().unwrap();
    a.advance().unwrap();
    b.advance().unwrap();
    assert_eq!(
        a.balance().fluctuations.proposals,
        b.balance().fluctuations.proposals
    );
    assert!(b.balance().accounted_energy().abs() < a.balance().accounted_energy().abs() * 0.1);
}

#[test]
fn a_failed_two_stage_drift_does_not_commit_the_intermediate_state() {
    let mut s = coupled()
        .with_two_stage_integrator()
        .unwrap()
        .with_thermal_fluctuations(NOISE)
        .unwrap();
    let mut control = s.clone();
    s.impulse([2., 1.], [100., 0.], [0.; 2]).unwrap();
    let before = s.balance();
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 0);
    assert_eq!(s.balance(), before);
    s.impulse([2., 1.], [-100., 0.], [0.; 2]).unwrap();
    s.advance().unwrap();
    control.advance().unwrap();
    assert_eq!(s.balance(), control.balance());
}

#[test]
fn changing_distant_viscosity_does_not_shift_the_local_random_stream() {
    let example = |remote: Dissipation| {
        ElasticSheet::<1>::uniform(12, 4, Material::REFERENCE, 0.05)
            .unwrap()
            .with_dissipation_fn(|x, _| match x {
                0 => remote,
                9 => Dissipation::viscous(0.2),
                _ => Dissipation::default(),
            })
            .unwrap()
            .with_thermal_fluctuations(NOISE)
            .unwrap()
    };
    let mut reference = example(Dissipation::default());
    let mut extra = example(Dissipation::viscous(0.4));
    let mut partial = example(Dissipation {
        bulk_viscosity: 0.2,
        ..Default::default()
    });
    for _ in 0..4 {
        for sheet in [&mut reference, &mut extra, &mut partial] {
            sheet.advance().unwrap();
        }
        let expected = reference.at([9.5, 1.5]).unwrap();
        assert_ne!(expected.velocity, [0.; 2]);
        for sheet in [&extra, &partial] {
            assert_eq!(sheet.at([9.5, 1.5]).unwrap(), expected);
            assert_ne!(sheet.at([0.5, 1.5]), reference.at([0.5, 1.5]));
        }
    }
}
