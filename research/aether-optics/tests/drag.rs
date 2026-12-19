use aether_optics::{
    Dissipation, ElasticSheet, HeatBath, LightDrag, LightProbes, Material, ThermalFeedback,
    ThermalFluctuations, Wind,
};

fn close(x: f64, y: f64, eps: f64) {
    assert!((x - y).abs() < eps, "{x:e} vs {y:e} (tol {eps:e})");
}

fn laws() -> [LightDrag; 3] {
    [
        LightDrag::NONE,
        LightDrag::new(0.5).unwrap(),
        LightDrag::FULL,
    ]
}

fn profile([x, y]: [usize; 2]) -> f64 {
    (0.7 * x as f64 + 0.2 * y as f64).cos()
}

fn coupled(two: bool, memory: bool) -> ElasticSheet<2> {
    let mut sheet = ElasticSheet::from_fn(7, 5, 1., 0.04, |x, y| {
        Material::new(1. + x as f64 / 20., 1. + y as f64 / 30.).unwrap()
    })
    .unwrap()
    .with_dissipation_fn(|x, _| Dissipation {
        shear_viscosity: 0.11,
        bulk_viscosity: 0.12,
        optical_viscosity: 0.08,
        optical_relaxation_time: if memory && x % 2 == 1 { 0.25 } else { 0. },
        absorption_rate: 0.1 * x as f64,
        conductivity: 0.12,
        specific_heat: 0.5,
    })
    .unwrap()
    .with_thermal_feedback(ThermalFeedback {
        expansion: 0.04,
        modulus_slope: 0.85,
        viscosity_slope: 1.2,
    })
    .unwrap()
    .with_heat_bath(HeatBath {
        surface: 0.025,
        ..Default::default()
    })
    .unwrap()
    .with_thermal_fluctuations(ThermalFluctuations {
        boltzmann: 1e-6,
        seed: 107,
    })
    .unwrap();
    if two {
        sheet = sheet.with_two_stage_integrator().unwrap();
    }
    sheet.impulse([3., 2.], [0.04, 0.1], [0.3, 0.]).unwrap();
    for _ in 0..5 {
        sheet.advance().unwrap();
    }
    sheet
}

#[test]
fn drag_fraction_is_applied_once() {
    let wind = Wind::new(0.12, -0.04).unwrap();
    assert_eq!(LightDrag::FULL.wind(wind), wind);
    assert_eq!(LightDrag::NONE.wind(wind), Wind::STILL);
    assert_eq!(LightDrag::fresnel(1.).unwrap(), LightDrag::NONE);
    let glass = LightDrag::fresnel(1.5).unwrap();
    close(glass.fraction(), 5. / 9., 1e-15);
    close(glass.wind(wind).components()[0], 0.12 * 5. / 9., 1e-15);
    for bad in [-0.01, 1.1, f64::NAN, f64::INFINITY] {
        assert!(LightDrag::new(bad).is_err());
    }
    for bad in [-2., 0., 0.9, f64::NAN, f64::INFINITY] {
        assert!(LightDrag::fresnel(bad).is_err());
    }
}

#[test]
fn weak_pulses_on_a_still_sheet_are_identical_and_dark_to_the_background() {
    let mut sheet = ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.08).unwrap();
    let mut p = LightProbes::launch(&sheet, laws(), 0.1, profile).unwrap();
    for _ in 0..20 {
        p.advance(&mut sheet).unwrap();
        let r = p.at(&sheet, [2.1, 1.2]).unwrap();
        assert_eq!(r.rate, [r.rate[0]; 3]);
        assert_eq!(r.displacement, [r.displacement[0]; 3]);
        assert_eq!(r.rate, r.laboratory_rate);
        assert_eq!(sheet.balance().energy(), 0.);
    }
}

#[test]
fn full_drag_tracks_a_native_mode_through_both_integrators() {
    for (two, memory) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut sheet = coupled(two, memory);
        let mut p = LightProbes::launch(&sheet, laws(), 0.003, profile).unwrap();
        sheet.kick_with_work(1, 0.003, profile).unwrap();
        let mut plain = sheet.clone();
        let mut difference = 0_f64;
        for _ in 0..35 {
            p.advance(&mut sheet).unwrap();
            plain.advance().unwrap();
            assert_eq!(sheet.balance(), plain.balance());
            assert_eq!(sheet.tick(), p.tick());
            for point in [[2.5, 1.4], [3.2, 2.2], [4.8, 1.7]] {
                let r = p.at(&sheet, point).unwrap();
                let local = sheet.at(point).unwrap();
                assert_eq!(local, plain.at(point).unwrap());
                assert_eq!(r.velocity, local.velocity);
                close(r.rate[2], local.light_rate[1], 2e-15);
                close(r.displacement[2], local.light[1], 2e-15);
                difference = difference.max((r.rate[2] - r.rate[0]).abs());
            }
        }
        assert!(difference > 1e-7);
        // Dropping the references does not displace the noise sequence.
        sheet.advance().unwrap();
        plain.advance().unwrap();
        assert_eq!(sheet.balance(), plain.balance());
    }
}

#[test]
fn relative_transport_conserves_mass_weighted_transverse_momentum() {
    let mut sheet = ElasticSheet::<1>::from_fn(6, 5, 1., 0.04, |x, y| {
        Material::new(1. + 0.15 * (x + y) as f64, 1.).unwrap()
    })
    .unwrap();
    sheet.impulse([3., 2.], [0.1, -0.04], [0.2]).unwrap();
    sheet.boost(Wind::new(0.06, -0.12).unwrap()).unwrap();
    let mut p = LightProbes::launch(&sheet, laws(), 0.1, profile).unwrap();
    let integral = |s: &ElasticSheet<1>, p: &LightProbes<3>| {
        let mut sum = [0.; 3];
        for y in 0..5 {
            for x in 0..6 {
                let r = p.at(s, s.node_position(x, y).unwrap()).unwrap();
                for (v, rate) in sum.iter_mut().zip(r.rate) {
                    *v += s.node_mass(x, y).unwrap() * rate;
                }
            }
        }
        sum
    };
    let initial = integral(&sheet, &p);
    for _ in 0..25 {
        p.advance(&mut sheet).unwrap();
    }
    for (a, b) in initial.into_iter().zip(integral(&sheet, &p)) {
        close(a, b, 1e-13);
    }
}

#[test]
fn fixed_observer_subtracts_exactly_the_convective_derivative() {
    let mut s = ElasticSheet::<1>::uniform(9, 5, Material::REFERENCE, 0.08).unwrap();
    s.boost(Wind::new(0.15, -0.08).unwrap()).unwrap();
    let mut p = LightProbes::launch(&s, laws(), 0.2, profile).unwrap();
    for _ in 0..10 {
        p.advance(&mut s).unwrap();
    }
    let q = p.at(&s, [3.4, 2.2]).unwrap();
    let dx = p.at(&s, [3.41, 2.2]).unwrap();
    let dy = p.at(&s, [3.4, 2.21]).unwrap();
    for (i, law) in laws().into_iter().enumerate() {
        let wind = 0.15 * (dx.displacement[i] - q.displacement[i]) / 0.01
            - 0.08 * (dy.displacement[i] - q.displacement[i]) / 0.01;
        close(
            q.rate[i] - q.laboratory_rate[i],
            law.fraction() * wind,
            1e-14,
        );
    }
}

#[test]
fn translating_sheet_splits_equal_path_times_in_drag_order() {
    let mut sheet = ElasticSheet::<1>::uniform(41, 5, Material::REFERENCE, 0.125).unwrap();
    sheet.boost(Wind::new(0.15, 0.).unwrap()).unwrap();
    let mut p = LightProbes::launch(&sheet, laws(), 0.01, |[x, _]| {
        (-0.5 * ((x as f64 - 20.) / 2.).powi(2)).exp()
    })
    .unwrap();
    let mut moment = [[0.; 3]; 2];
    let mut sum = moment;
    for tick in 1..=140 {
        p.advance(&mut sheet).unwrap();
        for (j, x) in [11., 29.].into_iter().enumerate() {
            for (i, rate) in p.at(&sheet, [x, 2.]).unwrap().rate.into_iter().enumerate() {
                moment[j][i] += tick as f64 * 0.125 * rate * rate;
                sum[j][i] += rate * rate;
            }
        }
    }
    let speeds: [[_; 3]; 2] =
        std::array::from_fn(|j| std::array::from_fn(|i| 9. * sum[j][i] / moment[j][i]));
    assert!(speeds[0][0] > speeds[0][1] && speeds[0][1] > speeds[0][2]);
    assert!(speeds[1][0] < speeds[1][1] && speeds[1][1] < speeds[1][2]);
    for (i, law) in laws().into_iter().enumerate() {
        close(speeds[1][i] - speeds[0][i], 0.30 * law.fraction(), 0.03);
    }
}

#[test]
fn rejected_probe_step_commits_neither_background_nor_random_draws() {
    for (two, memory) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut sheet = coupled(two, memory);
        let mut p = LightProbes::launch(&sheet, laws(), 0.001, profile).unwrap();
        sheet.boost(Wind::new(50., 0.).unwrap()).unwrap();
        let before = sheet.balance();
        let q = p.at(&sheet, [2., 2.]);
        let mut control = sheet.clone();
        let mut reference = p.clone();
        assert!(p
            .advance(&mut sheet)
            .unwrap_err()
            .contains("relative optical transport"));
        assert_eq!(sheet.balance(), before);
        assert_eq!(p.at(&sheet, [2., 2.]), q);
        let stop = Wind::new(-50., 0.).unwrap();
        sheet.boost(stop).unwrap();
        control.boost(stop).unwrap();
        for _ in 0..4 {
            p.advance(&mut sheet).unwrap();
            reference.advance(&mut control).unwrap();
            assert_eq!(sheet.balance(), control.balance());
            assert_eq!(p.at(&sheet, [2., 2.]), reference.at(&control, [2., 2.]));
        }
    }
}

#[test]
fn invalid_light_or_incompatible_history_is_rejected() {
    let mut s = ElasticSheet::<1>::uniform(4, 4, Material::REFERENCE, 0.08).unwrap();
    for work in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(LightProbes::launch(&s, laws(), work, profile).is_err());
    }
    for value in [0., f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(LightProbes::launch(&s, laws(), 0.1, |_| value).is_err());
    }
    assert!(LightProbes::launch(&s, [], 0.1, profile).is_err());
    let mut p = LightProbes::launch(&s, laws(), 0.1, profile).unwrap();
    assert!(p.at(&s, [f64::NAN, 1.]).is_none());
    assert!(p.at(&s, [-1., 1.]).is_none());
    let mut memory = s
        .clone()
        .with_dissipation(Dissipation {
            optical_viscosity: 0.1,
            optical_relaxation_time: 0.3,
            ..Default::default()
        })
        .unwrap();
    assert!(LightProbes::launch(&memory, laws(), 0.1, profile).is_ok());
    assert!(p.advance(&mut memory).is_err());
    for (w, dt) in [(4, 0.04), (5, 0.08), (4, 0.08)] {
        let mut other = ElasticSheet::<1>::uniform(w, 4, Material::REFERENCE, dt).unwrap();
        assert!(p.advance(&mut other).is_err());
        assert_eq!(other.tick(), 0);
    }
    s.advance().unwrap();
    assert!(p.at(&s, [1., 1.]).is_none());
    assert!(p.advance(&mut s).is_err());
    assert_eq!(p.tick(), 0);
    assert_eq!(s.tick(), 1);
}

#[test]
fn independent_sources_are_normalized_on_the_same_mesh() {
    let mut sheet = coupled(true, true);
    let before = sheet.balance();
    let mut p = LightProbes::launch_profiles(&sheet, [LightDrag::FULL; 3], 0.13, |[x, y]| {
        [
            if [x, y] == [1, 1] { 1. } else { 0. },
            if [x, y] == [4, 2] { -2. } else { 0. },
            profile([x, y]),
        ]
    })
    .unwrap();
    assert_eq!(sheet.balance(), before);
    let mut energy = [0.; 3];
    for y in 0..5 {
        for x in 0..7 {
            let r = p.node_rate(&sheet, x, y).unwrap();
            for (e, v) in energy.iter_mut().zip(r) {
                *e += 0.5 * sheet.node_mass(x, y).unwrap() * v * v;
            }
            if [x, y] != [1, 1] {
                assert_eq!(r[0], 0.);
            }
            if [x, y] != [4, 2] {
                assert_eq!(r[1], 0.);
            }
        }
    }
    for e in energy {
        close(e, 0.13, 1e-14);
    }
    assert!(LightProbes::launch_profiles(&sheet, laws(), 0.1, |_| [1., 0., 1.]).is_err());
    assert!(p.node_rate(&sheet, 7, 1).is_none());
    assert!(p.node_rate(&sheet, 1, usize::MAX).is_none());
    let mut single = LightProbes::launch(&sheet, [LightDrag::FULL], 0.13, profile).unwrap();
    let mut other = sheet.clone();
    for _ in 0..8 {
        p.advance(&mut sheet).unwrap();
        single.advance(&mut other).unwrap();
        assert_eq!(
            p.node_rate(&sheet, 2, 1).unwrap()[2],
            single.node_rate(&other, 2, 1).unwrap()[0]
        );
    }
    sheet.advance().unwrap();
    assert!(p.node_rate(&sheet, 1, 1).is_none());
}

#[test]
fn swapping_mass_matched_ports_is_reciprocal_on_a_stationary_inhomogeneous_sheet() {
    let mut sheet = ElasticSheet::<1>::from_fn(7, 5, 1., 0.06, |x, y| {
        Material::new(1. + 0.1 * x as f64, 1. + 0.07 * y as f64).unwrap()
    })
    .unwrap()
    .with_dissipation_fn(|x, _| Dissipation {
        optical_viscosity: 0.15,
        absorption_rate: 0.03 * x as f64,
        ..Default::default()
    })
    .unwrap()
    .with_two_stage_integrator()
    .unwrap();
    let mut p =
        LightProbes::launch_profiles(&sheet, [LightDrag::NONE, LightDrag::FULL], 0.5, |[x, y]| {
            [f64::from([x, y] == [1, 1]), f64::from([x, y] == [5, 3])]
        })
        .unwrap();
    let mut peak = 0_f64;
    for _ in 0..160 {
        p.advance(&mut sheet).unwrap();
        let ab = p.node_rate(&sheet, 5, 3).unwrap()[0] * sheet.node_mass(5, 3).unwrap().sqrt();
        let ba = p.node_rate(&sheet, 1, 1).unwrap()[1] * sheet.node_mass(1, 1).unwrap().sqrt();
        close(ab, ba, 5e-14);
        peak = peak.max(ab.abs());
    }
    assert!(peak > 0.01);
}

#[test]
fn matching_mesh_and_tick_do_not_permit_crossing_two_branches() {
    let mut left = coupled(true, true);
    let mut a = LightProbes::launch(&left, laws(), 0.003, profile).unwrap();
    a.advance(&mut left).unwrap();
    let (mut right, mut b) = (left.clone(), a.clone());
    right.boost(Wind::new(0.04, 0.).unwrap()).unwrap();
    b.advance(&mut right).unwrap();
    a.advance(&mut left).unwrap();
    assert_eq!(left.tick(), right.tick());
    let point = [3., 2.];
    let before = (a.at(&left, point).unwrap(), b.at(&right, point).unwrap());
    assert_ne!(before.0.velocity, before.1.velocity);
    assert!(a.at(&right, point).is_none());
    assert!(b.node_rate(&left, 2, 2).is_none());
    assert!(a.advance(&mut right).is_err());
    assert!(b.advance(&mut left).is_err());
    assert_eq!(
        before,
        (a.at(&left, point).unwrap(), b.at(&right, point).unwrap())
    );
    a.advance(&mut left).unwrap();
    b.advance(&mut right).unwrap();

    // A branch advanced without references also has its own trajectory.
    let mut unobserved = left.clone();
    unobserved.advance().unwrap();
    a.advance(&mut left).unwrap();
    assert_eq!(left.tick(), unobserved.tick());
    assert!(a.at(&unobserved, point).is_none());
    assert!(a.advance(&mut unobserved).is_err());
}
