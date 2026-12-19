//! End-to-end checks for the two independent structural memories.
use aether_optics::{
    Annealing, BondExchange, Compaction, Dissipation, ElasticSheet, FrozenOptics, HeatBath,
    LightDrag, LightProbes, Material, ThermalFeedback, ThermalFluctuations, Viscoplasticity, Wind,
};

type Sheet = ElasticSheet<2>;
type Result<T = ()> = std::result::Result<T, &'static str>;

const RECOVERY: Annealing = Annealing {
    shear_memory: 0.05,
    area_memory: 0.08,
    activation: 5.,
};
const LINKS: BondExchange = BondExchange {
    mechanical: 0.1,
    optical: 0.8,
    cohesion: 0.001,
    rate: 0.06,
    activation: 5.,
};

fn base(dt: f64) -> Result<Sheet> {
    Sheet::from_fn(6, 5, 1.3, dt, |x, y| {
        Material::new(1. + 0.07 * x as f64, 1. + 0.02 * y as f64).unwrap()
    })?
    .with_dissipation_fn(|x, _| Dissipation {
        shear_viscosity: 0.21,
        bulk_viscosity: 0.16,
        optical_viscosity: 0.18,
        optical_relaxation_time: if x % 2 == 0 { 0.4 } else { 0. },
        absorption_rate: 0.3,
        specific_heat: 0.5,
        conductivity: 0.04,
    })?
    .with_viscoplasticity(Viscoplasticity {
        shear_time: 1.,
        yield_strain: 0.,
        compaction: Some(Compaction {
            time: 0.9,
            yield_compression: 0.0001,
            limit: 0.08,
        }),
    })
}

fn coupled(dt: f64, slope: f64) -> Result<Sheet> {
    base(dt)?
        .with_bond_exchange(LINKS)?
        .with_annealing(RECOVERY)?
        .with_heat_bath(HeatBath {
            surface: 0.04,
            edge: 0.03,
            radiation: 0.002,
        })?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.06,
            modulus_slope: slope,
            viscosity_slope: 0.7,
        })
}

fn equal(a: &Sheet, b: &Sheet) {
    assert_eq!(a.tick(), b.tick());
    assert_eq!(a.balance(), b.balance());
    assert!(a.deformation_elements().eq(b.deformation_elements()));
    assert!(a.bond_cells().eq(b.bond_cells()));
    let [w, h] = a.dimensions();
    for y in 0..h {
        for x in 0..w {
            assert_eq!(a.thermal_node(x, y), b.thermal_node(x, y));
            assert_eq!(a.node_position(x, y), b.node_position(x, y));
        }
    }
}

#[test]
fn configuration_validates_units_and_preserves_the_unconfigured_law() -> Result {
    let s = Sheet::uniform(6, 5, Material::REFERENCE, 0.05)?;
    assert!(s.clone().with_annealing(RECOVERY).is_err());
    assert!(s.clone().with_bond_exchange(LINKS).is_err());
    assert!(s.clone().deposit_heat(|_, _| 1.).is_err());
    assert!(s
        .with_dissipation(Dissipation::default())?
        .with_viscoplasticity(Viscoplasticity::maxwell(1.))?
        .with_annealing(RECOVERY)
        .is_err());
    for bad in [f64::NAN, f64::INFINITY, -1.] {
        let s = base(0.05)?;
        for law in [
            Annealing {
                area_memory: bad,
                ..RECOVERY
            },
            Annealing {
                shear_memory: bad,
                ..RECOVERY
            },
            Annealing {
                activation: bad,
                ..RECOVERY
            },
        ] {
            assert!(s.clone().with_annealing(law).is_err());
        }
        for law in [
            BondExchange {
                mechanical: bad,
                ..LINKS
            },
            BondExchange {
                optical: bad,
                ..LINKS
            },
            BondExchange {
                cohesion: bad,
                ..LINKS
            },
            BondExchange { rate: bad, ..LINKS },
            BondExchange {
                activation: bad,
                ..LINKS
            },
        ] {
            assert!(s.clone().with_bond_exchange(law).is_err());
        }
    }
    for law in [
        BondExchange {
            cohesion: 0.,
            ..LINKS
        },
        BondExchange {
            mechanical: 0.,
            optical: 0.,
            ..LINKS
        },
        BondExchange {
            optical: 50.,
            ..LINKS
        },
    ] {
        assert!(base(0.05)?.with_bond_exchange(law).is_err());
    }
    let mut a = base(0.06)?;
    let mut b = a.clone().with_annealing(Annealing::default())?;
    assert_eq!(b.bond_cells().len(), 0);
    assert!(b.clone().with_annealing(RECOVERY).is_err());
    let attached = a.clone().with_bond_exchange(LINKS)?;
    assert!(attached.with_bond_exchange(LINKS).is_err());
    for sheet in [&mut a, &mut b] {
        sheet.pluck([2., 2.], [0.13, -0.17])?;
    }
    assert!(a.clone().with_bond_exchange(LINKS).is_err());
    for _ in 0..20 {
        a.advance()?;
        b.advance()?;
        equal(&a, &b);
    }
    assert!(a.clone().with_annealing(RECOVERY).is_err());
    assert!(a.with_bond_exchange(LINKS).is_err());
    Ok(())
}

#[test]
fn a_heat_pulse_cannot_reset_optical_or_structural_history() -> Result {
    let mut s = coupled(0.06, 1.7)?;
    s.pluck([2., 2.], [0.18, -0.23])?;
    for _ in 0..22 {
        s.advance()?;
    }
    let before = s.clone();
    let b = s.balance();
    assert!(b.hardening > 0. && b.bond_storage > 0. && b.optical > 0.);
    for bad in [-0.1, f64::NAN, f64::INFINITY, f64::MAX, 1e5] {
        assert!(s
            .deposit_heat(|p, _| if p == [4, 3] { bad } else { 0.01 })
            .is_err());
        equal(&s, &before);
    }
    let mut entropy = 0.;
    let heat = s.deposit_heat(|[x, y], node| {
        let dq = node.capacity * 0.025 * (x + y) as f64;
        entropy += node.capacity * (dq / (node.capacity + node.energy)).ln_1p();
        dq
    })?;
    let now = s.balance();
    assert!((now.energy() - b.energy() - heat).abs() < 1e-13);
    assert!((now.entropy_change() - b.entropy_change() - entropy).abs() < 1e-13);
    assert_eq!(s.tick(), before.tick());
    assert!(s.bond_cells().eq(before.bond_cells()));
    assert!(s.deformation_elements().eq(before.deformation_elements()));
    assert_eq!(b.generated, now.generated);
    assert_eq!(b.exchange, now.exchange);
    assert_eq!(b.optical, now.optical);
    assert_eq!(b.thermoelastic, now.thermoelastic);
    let mut heated = before;
    heated.deposit_heat(|[x, y], p| p.capacity * 0.025 * (x + y) as f64)?;
    for _ in 0..4 {
        s.advance()?;
        heated.advance()?;
        equal(&s, &heated);
    }
    let warm = s.balance();
    let bonds = s.bond_cells().collect::<Vec<_>>();
    let removed = s.absorb_light()?;
    let after = s.balance();
    assert_eq!(after.optical, 0.);
    assert!(removed > 0. && (after.energy() + removed - warm.energy()).abs() < 1e-13);
    assert!((after.entropy_change() - warm.entropy_change()).abs() < 1e-13);
    assert_eq!(warm.bond_storage, after.bond_storage);
    assert!(s.bond_cells().eq(bonds));
    Ok(())
}

#[test]
fn optical_link_loss_is_seen_by_native_and_weak_light_once() -> Result {
    let mut s = coupled(0.06, 1.5)?.with_two_stage_integrator()?;
    s.kick_with_work(0, 0.2, |p| if p == [2, 2] { 1. } else { 0. })?;
    for _ in 0..20 {
        s.advance()?;
    }
    let source = |p| if p == [1, 2] { 1. } else { 0. };
    let mut probes = LightProbes::launch(&s, [LightDrag::FULL], 0.001, source)?;
    s.kick_with_work(1, 0.001, source)?;
    let mut twin = s.clone();
    for k in 0..80 {
        if k == 12 {
            for medium in [&mut s, &mut twin] {
                medium.deposit_heat(|[x, _], p| 0.04 * x as f64 * p.capacity)?;
            }
        }
        probes.advance(&mut s)?;
        twin.advance()?;
        equal(&s, &twin);
        for p in [[1.3, 0.8], [3., 2.], [4.4, 3.8]] {
            let rate = s.at(p).unwrap().light_rate[1];
            assert!((rate - probes.at(&s, p).unwrap().rate[0]).abs() < 2e-16);
        }
    }
    assert!(s.balance().generated.rearrangement > 0.);
    Ok(())
}

#[test]
fn closed_work_budget_converges_and_structural_transfer_increases_entropy() -> Result {
    for slope in [-0.6, 0., 1.6] {
        let mut last = 1.;
        for steps in [60, 120, 240] {
            let mut s = coupled(4.8 / steps as f64, slope)?.with_two_stage_integrator()?;
            s.kick_with_work(0, 0.15, |p| if p == [2, 2] { 1. } else { 0. })?;
            let mut supplied = 0.15;
            let mut old = s.balance();
            for k in 0..steps {
                if k == steps / 3 {
                    supplied += s.deposit_heat(|_, p| p.capacity * 0.07)?;
                }
                s.advance()?;
                let b = s.balance();
                assert!(b.generated.rearrangement >= old.generated.rearrangement);
                assert!(b.generated.decompaction >= old.generated.decompaction);
                assert!(b.total_entropy_change() + 1e-13 >= old.total_entropy_change());
                assert!(b.angular_momentum.abs() < 2e-14);
                assert!(b.momentum[0].hypot(b.momentum[1]) < 2e-14);
                assert!(
                    s.bond_cells()
                        .all(|v| (0.0..=1.).contains(&v.unbound())
                            && v.bound.iter().all(|m| *m >= 0.))
                );
                for e in s.deformation_elements() {
                    let [[a, b], [c, d]] = e.rest_metric;
                    assert!(((-0.08f64).exp()..=1.).contains(&e.rest_area_ratio));
                    assert!((a * d - b * c - e.rest_area_ratio.powi(2)).abs() < 1e-14);
                }
                old = b;
            }
            assert!(old.generated.compaction > 0. && old.generated.decompaction > 0.);
            assert!(old.generated.rearrangement > 0. && old.generated.plastic_shear > 0.);
            let error = (old.accounted_energy() - supplied).abs();
            println!("slope={slope}, steps={steps}, error={error:e}");
            assert!(error < 0.35 * last);
            last = error;
        }
        assert!(last < 2e-6);
    }
    Ok(())
}

#[test]
fn rejected_drift_discards_trial_bonds_shapes_heat_and_random_draws() -> Result {
    let mut s = coupled(0.04, 1.2)?.with_thermal_fluctuations(ThermalFluctuations {
        boltzmann: 1e-6,
        seed: 7,
    })?;
    s.pluck([2., 1.], [0.18, 0.])?;
    for _ in 0..10 {
        s.advance()?;
    }
    let mut test = LightProbes::launch(&s, [LightDrag::NONE], 0.01, |_| 1.)?;
    let mut other = test.clone();
    s.boost(Wind::new(15., 0.)?)?;
    let mut twin = s.clone();
    assert!(test.advance(&mut s).is_err());
    equal(&s, &twin);
    for sheet in [&mut s, &mut twin] {
        sheet.boost(Wind::new(-15., 0.)?)?;
    }
    test.advance(&mut s)?;
    other.advance(&mut twin)?;
    equal(&s, &twin);
    assert_eq!(test.at(&s, [3., 2.]), other.at(&twin, [3., 2.]));
    Ok(())
}

#[test]
fn frozen_ablation_changes_only_the_new_specimen() -> Result {
    let mut s = base(0.06)?.with_bond_exchange(BondExchange {
        cohesion: 1e-6,
        ..LINKS
    })?;
    s.pluck([2., 2.], [0.32, 0.])?;
    s.advance()?;
    let before = s.clone();
    assert!(s.bond_cells().any(|m| m.bound.contains(&0.)));
    let specimen = |m| {
        FrozenOptics::launch_with_bonds(
            &s,
            |_, p| p,
            |_, m, j| m.density() / j,
            |_| m,
            0.5,
            |p, _| [if p == [2, 2] { 1. } else { 0. }],
        )
    };
    for invalid in [[1., 1.], [-0.1, 0.3], [f64::NAN, 0.]] {
        assert!(specimen(invalid).is_err());
    }
    let mut measured = FrozenOptics::launch(
        &s,
        |_, p| p,
        |_, m, j| m.density() / j,
        0.5,
        |p, _| [if p == [2, 2] { 1. } else { 0. }],
    )?;
    let mut repaired = specimen([0.5; 2])?;
    for _ in 0..6 {
        measured.advance()?;
        repaired.advance()?;
    }
    let level = |x: &FrozenOptics<1>| x.at([3., 3.]).unwrap().rate[0];
    assert!((level(&measured) - level(&repaired)).abs() > 1e-4);
    assert_eq!(measured.bond_fluxes().count(), 40);
    equal(&s, &before);
    Ok(())
}

#[test]
fn diagonal_tensor_predicts_the_energy_of_an_affine_optical_gradient() -> Result {
    let mut sheet = base(0.05)?.with_bond_exchange(LINKS)?;
    sheet.pluck([1., 1.], [0.3, 0.])?;
    for _ in 0..9 {
        sheet.advance()?;
    }
    let mut asymmetric = false;
    let mut reduced = false;
    for b in sheet.bond_cells() {
        let [[xx, xy], [yx, yy]] = b.optical_tensor;
        assert_eq!(xy, yx);
        assert_eq!(xx, yy);
        asymmetric |= xy.abs() > 1e-5;
        reduced |= xx < 0.99 * LINKS.optical;
        for [x, y] in [[1., 1.], [-1., 1.], [0.37, 0.12]] {
            let exact =
                LINKS.optical * (b.bound[0] * (x + y) * (x + y) + b.bound[1] * (x - y) * (x - y));
            assert!((x * (xx * x + xy * y) + y * (yx * x + yy * y) - exact).abs() < 1e-14);
        }
    }
    assert!(asymmetric && reduced);
    Ok(())
}

#[test]
fn combined_stiffness_limit_is_checked_independent_of_configuration_order() -> Result {
    let law = ThermalFeedback {
        modulus_slope: 1.,
        ..Default::default()
    };
    let links = BondExchange {
        optical: 2.5,
        ..LINKS
    };
    let bare =
        Sheet::uniform(4, 4, Material::REFERENCE, 0.1)?.with_dissipation(Dissipation::default())?;
    for mut s in [
        bare.clone()
            .with_thermal_feedback(law)?
            .with_bond_exchange(links)?,
        bare.with_bond_exchange(links)?.with_thermal_feedback(law)?,
    ] {
        let old = s.clone();
        assert!(s.deposit_heat(|_, p| p.capacity * 0.4).is_err());
        equal(&s, &old);
    }
    Ok(())
}

#[test]
fn heat_speeds_repair_only_when_the_rate_is_activated() -> Result {
    for activation in [0., 5.] {
        let mut s = Sheet::uniform(4, 4, Material::REFERENCE, 0.06)?
            .with_dissipation(Dissipation::default())?
            .with_bond_exchange(BondExchange {
                mechanical: 0.,
                activation,
                ..LINKS
            })?;
        s.pluck([1., 1.], [0.3, -0.1])?;
        s.advance()?;
        // Extract the last transverse field explicitly for a dark analytic
        // control. With no radial spring there is now no load on the bonds.
        s.absorb_light()?;
        let free = |s: &Sheet| s.bond_cells().map(|c| c.unbound()).sum::<f64>();
        let initial = free(&s);
        assert!(initial > 0.);
        let mut warm = s.clone();
        warm.deposit_heat(|_, p| 0.25 * p.capacity)?;
        for _ in 0..30 {
            s.advance()?;
            warm.advance()?;
        }
        assert!(free(&s) < initial);
        assert_eq!(s.balance().optical, 0.);
        assert_eq!(warm.balance().optical, 0.);
        if activation == 0. {
            assert!(s.bond_cells().eq(warm.bond_cells()));
            let predicted = initial * (-30. * 0.06 * LINKS.rate).exp();
            assert!((free(&s) - predicted).abs() < 1e-14);
        } else {
            assert!(free(&warm) < 0.9 * free(&s));
        }
    }
    Ok(())
}

#[test]
fn all_mechanical_and_structural_work_reaches_a_closed_heat_store() -> Result {
    let mut s = base(0.05)?
        .with_annealing(RECOVERY)?
        .with_bond_exchange(LINKS)?;
    s.pluck([2., 2.], [0.2, -0.14])?;
    for _ in 0..80 {
        s.advance()?;
    }
    let b = s.balance();
    assert!(b.generated.rearrangement > 0. && b.generated.decompaction > 0.);
    assert!(b.generated.compaction > 0. && b.generated.plastic_shear > 0.);
    assert!((b.thermal - b.generated.total()).abs() < 5e-15);
    Ok(())
}
