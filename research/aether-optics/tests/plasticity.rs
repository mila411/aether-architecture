use aether_optics::{
    Compaction, DeformationElement, Dissipation, ElasticSheet, HeatBath, LightDrag, LightProbes,
    Material, ThermalFeedback, ThermalFluctuations, Viscoplasticity, Wind,
};

fn law() -> Viscoplasticity {
    Viscoplasticity {
        shear_time: 1.3,
        yield_strain: 0.0001,
        compaction: Some(Compaction {
            time: 0.8,
            yield_compression: 0.0001,
            limit: 0.08,
        }),
    }
}

fn history(s: &ElasticSheet<2>) -> Vec<DeformationElement> {
    s.deformation_elements().collect()
}

fn base(dt: f64) -> ElasticSheet<2> {
    ElasticSheet::from_fn(6, 5, 1.3, dt, |x, y| {
        Material::new(1. + 0.05 * x as f64, 1. + 0.03 * y as f64).unwrap()
    })
    .unwrap()
    .with_dissipation_fn(|x, _| Dissipation {
        shear_viscosity: 0.19,
        bulk_viscosity: 0.12,
        optical_viscosity: 0.12,
        optical_relaxation_time: if x % 2 == 0 { 0.3 } else { 0. },
        absorption_rate: 0.4,
        specific_heat: 0.6,
        conductivity: 0.08,
    })
    .unwrap()
}

fn coupled(dt: f64, a: f64) -> ElasticSheet<2> {
    base(dt)
        .with_viscoplasticity(law())
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.04,
            modulus_slope: a,
            viscosity_slope: 0.7,
        })
        .unwrap()
        .with_heat_bath(HeatBath {
            surface: 0.08,
            edge: 0.06,
            radiation: 0.002,
        })
        .unwrap()
}

#[test]
fn validates_physical_parameters_and_requires_an_initial_heat_store() {
    let bare = ElasticSheet::<2>::uniform(2, 2, Material::REFERENCE, 0.08).unwrap();
    assert!(bare.with_viscoplasticity(law()).is_err());
    for value in [-1., f64::NAN, f64::INFINITY, 0.] {
        for field in 0..5 {
            let mut config = law();
            let c = config.compaction.as_mut().unwrap();
            match field {
                0 => config.shear_time = value,
                1 => c.time = value,
                2 => c.limit = value,
                3 => config.yield_strain = value,
                _ => c.yield_compression = value,
            }
            let ok = value == 0. && field >= 3;
            assert_eq!(base(0.04).with_viscoplasticity(config).is_ok(), ok);
        }
    }
    let mut s = base(0.04);
    let configured = s.clone().with_viscoplasticity(law()).unwrap();
    assert!(configured.with_viscoplasticity(law()).is_err());
    s.advance().unwrap();
    assert!(s.with_viscoplasticity(law()).is_err());
}

#[test]
fn below_yield_the_original_elastic_sheet_is_unchanged() {
    let mut a = base(0.08);
    let mut b = a
        .clone()
        .with_viscoplasticity(Viscoplasticity {
            yield_strain: 1.,
            compaction: None,
            ..law()
        })
        .unwrap();
    for s in [&mut a, &mut b] {
        s.pluck([2., 1.], [0.12, 0.03]).unwrap();
    }
    for _ in 0..40 {
        a.advance().unwrap();
        b.advance().unwrap();
        assert_eq!(a.balance(), b.balance());
        assert_eq!(history(&a), history(&b));
    }
    assert!(a.balance().strain > 0.);
    assert!(b
        .deformation_elements()
        .all(|e| e.rest_shear == 0. && e.rest_area_ratio == 1.));
}

#[test]
fn translation_cannot_write_a_rest_metric_or_warm_the_sheet() {
    let mut s = coupled(0.04, 1.);
    s.boost(Wind::new(-0.15, 0.09).unwrap()).unwrap();
    for _ in 0..20 {
        s.advance().unwrap();
    }
    for e in s.deformation_elements() {
        assert_eq!(e.rest_metric, [[1., 0.], [0., 1.]]);
        assert_eq!(e.shear, 0.);
        assert_eq!(e.area_ratio, 1.);
    }
    assert_eq!(s.balance().generated.total(), 0.);
}

#[test]
fn optical_work_alone_writes_shape_and_heat_without_creating_momentum() {
    let mut s = base(0.04)
        .with_viscoplasticity(law())
        .unwrap()
        .with_two_stage_integrator()
        .unwrap();
    s.kick_with_work(0, 0.15, |p| if p == [3, 2] { 1. } else { 0. })
        .unwrap();
    let mut old = history(&s);
    for _ in 0..140 {
        s.advance().unwrap();
        let b = s.balance();
        assert!((b.thermal - b.generated.total()).abs() < 1e-14);
        assert!(b.momentum[0].hypot(b.momentum[1]) < 5e-14);
        assert!(b.angular_momentum.abs() < 5e-14);
        for ((prev, now), v) in old
            .iter_mut()
            .zip(s.deformation_elements())
            .zip(s.flow_elements())
        {
            assert_eq!(now.cell, v.cell);
            assert_eq!(now.area_ratio, 2. * v.area);
            assert!(now.rest_area_ratio <= prev.rest_area_ratio);
            assert!(now.rest_area_ratio >= (-0.08_f64).exp());
            let [[a, b], [c, d]] = now.rest_metric;
            assert_eq!(b, c);
            assert!((a * d - b * c - now.rest_area_ratio.powi(2)).abs() < 1e-14);
            *prev = now;
        }
    }
    let b = s.balance();
    assert!(b.generated.plastic_shear > 0. && b.generated.compaction > 0.);
    assert!(old.iter().any(|e| e.rest_shear > 1e-4));
    assert!((b.energy() - 0.15).abs() < 0.00002);
    let mut memory = s.clone();
    memory.absorb_light().unwrap();
    assert_eq!(history(&memory), old);
    assert_eq!(memory.balance().strain, b.strain);
    assert_eq!(memory.balance().optical, 0.);
    assert_eq!(memory.balance().generated, b.generated);
    memory.pluck([2.1, 2.1], [0., 0.12]).unwrap();
    assert_eq!(history(&memory), old);
    assert_eq!(memory.balance().strain, b.strain);
    assert_ne!(s.balance().optical, memory.balance().optical);
}

#[test]
fn energy_error_falls_with_dt_for_both_integrators_and_signed_thermal_slopes() {
    for two in [false, true] {
        for slope in [-0.8, 0.85, 2.] {
            let mut previous = f64::INFINITY;
            for n in [50, 100, 200] {
                let mut s = coupled(4. / n as f64, slope);
                if two {
                    s = s.with_two_stage_integrator().unwrap();
                }
                s.pluck([3., 2.], [0.18, -0.2]).unwrap();
                s.impulse([1., 1.], [0.06, -0.025], [0., 0.15]).unwrap();
                let start = s.balance();
                let mut old = start;
                let mut error = 0_f64;
                for _ in 0..n {
                    s.advance().unwrap();
                    let now = s.balance();
                    assert!(now.total_entropy_change() + 1e-13 >= old.total_entropy_change());
                    assert!(now.generated.mechanical() >= old.generated.mechanical());
                    assert!((now.angular_momentum - start.angular_momentum).abs() < 5e-14);
                    error = error.max((now.accounted_energy() / start.energy() - 1.).abs());
                    old = now;
                }
                assert!(old.generated.plastic_shear > 0. && old.generated.compaction > 0.);
                assert!(old.generated.relaxation > 0. && old.exchange.to_bath > 0.);
                println!("two={two}, slope={slope}, n={n}, error={error}");
                assert!(error < previous * 0.34);
                previous = error;
                let before = s.balance();
                let removed = s.absorb_light().unwrap();
                let after = s.balance();
                assert!((before.entropy_change() - after.entropy_change()).abs() < 1e-13);
                assert!((before.energy() - after.energy() - removed).abs() < 1e-13);
            }
        }
    }
}

#[test]
fn probes_and_native_light_sample_identical_losses_without_disturbing_flow() {
    let mut s = coupled(0.04, 2.)
        .with_two_stage_integrator()
        .unwrap()
        .with_thermal_fluctuations(ThermalFluctuations {
            boltzmann: 1e-7,
            seed: 2405,
        })
        .unwrap();
    s.pluck([3., 2.], [0.22, 0.]).unwrap();
    for _ in 0..14 {
        s.advance().unwrap();
    }
    let profile = |[x, y]: [usize; 2]| (x + y) as f64 - 3.;
    let mut light =
        LightProbes::launch(&s, [LightDrag::NONE, LightDrag::FULL], 0.01, profile).unwrap();
    s.kick_with_work(1, 0.01, profile).unwrap();
    let mut reference = s.clone();
    for _ in 0..35 {
        reference.advance().unwrap();
        light.advance(&mut s).unwrap();
        assert_eq!(s.balance(), reference.balance());
        assert_eq!(history(&s), history(&reference));
        for y in 0..5 {
            for x in 0..6 {
                let actual = s.absorption_power(x, y).unwrap()[1];
                let test = light.absorption_power(&s, x, y).unwrap()[1];
                assert!((actual - test).abs() < 1e-16);
            }
        }
        assert!(light.absorption_power(&s, 6, 0).is_none());
        assert!(light.absorption_power(&reference, 1, 1).is_none());
    }
    assert!(s.balance().generated.compaction > 0.);
    assert!(s.balance().generated.plastic_shear > 0.);
}

#[test]
fn rejected_step_cannot_commit_flow_heat_or_probe_state() {
    let mut s = coupled(0.04, 1.2);
    s.pluck([2., 1.], [0.18, 0.]).unwrap();
    for _ in 0..12 {
        s.advance().unwrap();
    }
    let mut reference = s.clone();
    let mut light = LightProbes::launch(&s, [LightDrag::NONE], 0.01, |_| 1.).unwrap();
    let mut other = light.clone();
    let wind = Wind::new(15., 0.).unwrap();
    s.boost(wind).unwrap();
    let b = s.balance();
    let shapes = history(&s);
    let reading = light.at(&s, [3., 2.]);
    assert!(light.advance(&mut s).is_err());
    assert_eq!(s.tick(), 12);
    assert_eq!(s.balance(), b);
    assert_eq!(history(&s), shapes);
    assert_eq!(light.at(&s, [3., 2.]), reading);
    s.boost(Wind::new(-15., 0.).unwrap()).unwrap();
    reference.boost(wind).unwrap();
    reference.boost(Wind::new(-15., 0.).unwrap()).unwrap();
    light.advance(&mut s).unwrap();
    other.advance(&mut reference).unwrap();
    assert_eq!(history(&s), history(&reference));
    assert_eq!(s.balance(), reference.balance());
}

#[test]
fn observers_moving_with_a_boosted_sheet_agree_on_its_history_and_signal() {
    let mut a = coupled(0.04, 0.7).with_two_stage_integrator().unwrap();
    a.pluck([2., 2.], [0.23, 0.]).unwrap();
    for _ in 0..20 {
        a.advance().unwrap();
    }
    let mut b = a.clone();
    let (vx, vy) = (0.16, -0.08);
    b.boost(Wind::new(vx, vy).unwrap()).unwrap();
    for s in [&mut a, &mut b] {
        s.kick_with_work(1, 0.01, |p| if p == [1, 2] { 1. } else { 0. })
            .unwrap();
    }
    let mut fixed = 0_f64;
    let mut moving = 0_f64;
    for n in 1..=80 {
        a.advance().unwrap();
        b.advance().unwrap();
        let dt = n as f64 * a.time_step();
        for (x, y) in a.deformation_elements().zip(b.deformation_elements()) {
            assert!((x.rest_shear - y.rest_shear).abs() < 1e-13);
            assert!((x.rest_area_ratio - y.rest_area_ratio).abs() < 1e-13);
        }
        let light = a.at([3.1, 2.1]).unwrap().light_rate[1];
        let shifted = b.at([3.1 + vx * dt, 2.1 + vy * dt]).unwrap().light_rate[1];
        let stationary = b.at([3.1, 2.1]).unwrap().light_rate[1];
        fixed = fixed.max((light - stationary).abs());
        moving = moving.max((light - shifted).abs());
    }
    println!("following={moving:e}, fixed={fixed:e}");
    assert!(fixed > 1e-4 && moving < 1e-13);
}

fn flowing(dt: f64) -> ElasticSheet<2> {
    ElasticSheet::<2>::from_fn(6, 5, 1.3, dt, |x, y| {
        Material::new(1. + 0.05 * x as f64, 1. + 0.03 * y as f64).unwrap()
    })
    .unwrap()
    .with_dissipation(Dissipation {
        shear_viscosity: 0.19,
        bulk_viscosity: 0.12,
        optical_viscosity: 0.1,
        absorption_rate: 0.23,
        specific_heat: 0.6,
        conductivity: 0.08,
        ..Default::default()
    })
    .unwrap()
}

#[test]
fn main_spring_cannot_be_relaxed_twice_or_overwrite_a_wave() {
    let bare = ElasticSheet::<2>::uniform(6, 5, Material::REFERENCE, 0.08).unwrap();
    assert!(bare.with_transverse_flow(1.).is_err());
    assert!(base(0.08).with_transverse_flow(1.).is_err());
    let mut s = flowing(0.08);
    assert_eq!(s.transverse_flow_time(), None);
    for t in [-1., 0., f64::from_bits(1), f64::INFINITY, f64::NAN] {
        assert!(s.clone().with_transverse_flow(t).is_err());
    }
    let configured = s.clone().with_transverse_flow(0.5).unwrap();
    assert_eq!(configured.transverse_flow_time(), Some(0.5));
    assert!(configured.with_transverse_flow(0.5).is_err());
    s.pluck([1., 1.], [0.15, 0.]).unwrap();
    assert!(s.clone().with_transverse_flow(0.5).is_err());
    s.absorb_light().unwrap();
    s.advance().unwrap();
    assert!(s.with_transverse_flow(0.5).is_err());
}

#[test]
fn thermal_work_of_both_flowing_springs_converges_and_remains_reversible_on_extraction(
) -> Result<(), &'static str> {
    for a in [0., -0.6, 2.] {
        let mut previous = f64::INFINITY;
        for n in [50, 100, 200] {
            let mut s = flowing(4. / n as f64)
                .with_transverse_flow(0.7)?
                .with_thermal_feedback(ThermalFeedback {
                    expansion: 0.07,
                    modulus_slope: a,
                    viscosity_slope: 1.2,
                })?
                .with_viscoplasticity(law())?
                .with_two_stage_integrator()?;
            s.pluck([3., 2.], [0.23, 0.])?;
            let mut prev = s.balance();
            let mut err = 0_f64;
            let mut probe = None;
            let profile = |p: [usize; 2]| if p == [1, 2] { 1. } else { 0. };
            let mut start = prev.energy();
            for i in 0..n {
                if i == n / 5 {
                    let before = s.balance();
                    s.pluck([2., 1.], [0.12, 0.])?;
                    assert!((s.balance().entropy_change() - before.entropy_change()).abs() < 1e-13);
                    probe = Some(LightProbes::launch(&s, [LightDrag::FULL], 0.04, profile)?);
                    s.kick_with_work(1, 0.04, profile)?;
                    start += s.balance().energy() - before.energy();
                }
                if let Some(p) = probe.as_mut() {
                    p.advance(&mut s)?;
                    let test = p.at(&s, [2.3, 2.2]).unwrap().rate[0];
                    let actual = s.at([2.3, 2.2]).unwrap().light_rate[1];
                    assert!((test - actual).abs() < 1e-13);
                } else {
                    s.advance()?;
                }
                let b = s.balance();
                err = err.max((b.energy() - start).abs());
                assert!(b.total_entropy_change() + 1e-13 >= prev.total_entropy_change());
                assert!(b.generated.relaxation >= prev.generated.relaxation);
                prev = b;
            }
            assert!(
                prev.generated.plastic_shear > 0.
                    && prev.generated.compaction > 0.
                    && prev.generated.relaxation > 0.
            );
            println!("transverse a={a} n={n} max={err}");
            assert!(err < previous * 0.32);
            previous = err;
            let shapes = history(&s);
            let removed = s.absorb_light()?;
            let after = s.balance();
            assert!((after.entropy_change() - prev.entropy_change()).abs() < 1e-13);
            assert!((after.energy() + removed - prev.energy()).abs() < 1e-13);
            assert_eq!(after.optical, 0.);
            assert_eq!(shapes, history(&s));
            s.advance()?;
            assert_eq!(s.balance().optical, 0.);
        }
    }
    Ok(())
}
