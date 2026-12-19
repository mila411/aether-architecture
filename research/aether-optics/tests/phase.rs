//! Checks of the constitutive law, independent of receiver behaviour.
use aether_optics::{
    Annealing, BondExchange, Dissipation, ElasticSheet, FrozenOptics, HeatBath, LightDrag,
    LightProbes, Material, PhaseTransition, ThermalFeedback, Viscoplasticity, Wind,
};

type Sheet = ElasticSheet<2>;
type Result<T = ()> = std::result::Result<T, &'static str>;

const LINKS: BondExchange = BondExchange {
    mechanical: 0.10,
    optical: 0.8,
    cohesion: 0.0003,
    rate: 0.,
    activation: 5.,
};
const LAW: PhaseTransition = PhaseTransition {
    quartic: 0.0003,
    mixing: 0.,
    entropy: 0.0025,
    reference_temperature: 1.08,
    interface: 0.00015,
    mobility: 400.,
};

fn network(w: usize, h: usize, dt: f64) -> Result<Sheet> {
    Sheet::uniform(w, h, Material::REFERENCE, dt)?
        .with_dissipation(Dissipation {
            specific_heat: 0.1,
            ..Default::default()
        })?
        .with_bond_exchange(LINKS)
}

fn one() -> Result<Sheet> {
    network(2, 2, 0.08)?.with_phase_transition(LAW)
}

fn average(s: &Sheet) -> f64 {
    s.phase_cells().map(|p| p.disorder).sum::<f64>() / s.phase_cells().len() as f64
}

#[test]
fn validation_and_no_change_to_a_dark_cold_network() -> Result {
    assert!(Sheet::uniform(2, 2, Material::REFERENCE, 0.08)?
        .with_phase_transition(LAW)
        .is_err());
    let mut base = network(5, 3, 0.08)?;
    assert_eq!(base.phase_cells().len(), 0);
    for bad in [-1., f64::INFINITY, f64::NAN] {
        for law in [
            PhaseTransition {
                quartic: bad,
                ..LAW
            },
            PhaseTransition { mixing: bad, ..LAW },
            PhaseTransition {
                reference_temperature: bad,
                ..LAW
            },
            PhaseTransition {
                entropy: bad,
                ..LAW
            },
            PhaseTransition {
                interface: bad,
                ..LAW
            },
            PhaseTransition {
                mobility: bad,
                ..LAW
            },
        ] {
            assert!(base.clone().with_phase_transition(law).is_err());
        }
    }
    for law in [
        PhaseTransition { quartic: 0., ..LAW },
        PhaseTransition { entropy: 0., ..LAW },
        PhaseTransition {
            mobility: 0.,
            ..LAW
        },
        PhaseTransition {
            mobility: 1e6,
            ..LAW
        },
        PhaseTransition {
            mixing: 0.001,
            ..LAW
        },
    ] {
        assert!(base.clone().with_phase_transition(law).is_err());
    }
    let mut s = base.clone().with_phase_transition(LAW)?;
    assert!(s.clone().with_phase_transition(LAW).is_err());
    for _ in 0..20 {
        base.advance()?;
        s.advance()?;
    }
    assert_eq!(base.balance(), s.balance());
    assert!(base.bond_cells().eq(s.bond_cells()));
    assert_eq!(s.phase_cells().len(), 8);
    assert_eq!(average(&s), 0.);
    assert!(base.with_phase_transition(LAW).is_err());
    Ok(())
}

#[test]
fn disorder_absorbs_sensible_heat_and_recovery_returns_it() -> Result {
    let mut s = one()?.with_heat_bath(HeatBath {
        surface: 0.002,
        ..Default::default()
    })?;
    let input = s.deposit_heat(|_, n| 0.22 * n.capacity)?;
    let mut max: f64 = 0.;
    let mut old = s.balance();
    for _ in 0..1600 {
        s.advance()?;
        let p = average(&s);
        let b = s.balance();
        let g = b.generated;
        max = max.max(g.latent);
        let w = LAW.quartic * p.powi(2) * (1. - p).powi(2)
            + LAW.entropy * (LAW.reference_temperature - 1.) * p;
        assert!((b.phase_storage - w).abs() < 1e-15);
        assert!((b.phase_entropy - LAW.entropy * p).abs() < 1e-15);
        assert!((b.accounted_energy() - input).abs() < 2e-14);
        assert!((b.thermal + b.exchange.net() - input - g.phase + g.latent).abs() < 2e-14);
        assert_eq!(g.phase, g.total());
        assert!(g.phase >= old.generated.phase);
        assert!(b.total_entropy_change() + 1e-14 >= old.total_entropy_change());
        assert!((b.energy() - b.entropy_change() - b.availability()).abs() < 1e-14);
        assert!(s.bond_cells().all(|c| c.bound == [(1. - p) / 2.; 2]));
        old = b;
    }
    assert!(max > LAW.entropy && old.generated.latent < max / 4.);
    assert_eq!(average(&s), 0.);
    assert!(old.generated.phase > 0.);
    Ok(())
}

#[test]
fn a_single_mobile_front_counts_shared_edges_once() -> Result {
    let mut s = network(6, 4, 0.08)?.with_phase_transition(PhaseTransition {
        mixing: LAW.quartic / 2.,
        ..LAW
    })?;
    let input = s.deposit_heat(|[x, _], n| if x < 2 { 0.25 * n.capacity } else { 0. })?;
    let mut old = s.balance();
    for _ in 0..128 {
        s.advance()?;
        let b = s.balance();
        let cells: Vec<_> = s.phase_cells().collect();
        let mut w = 0.;
        for p in &cells {
            let u = p.disorder;
            let z = u * (1. - u);
            w += LAW.quartic * z * z - LAW.quartic * z / 4.
                + LAW.entropy * (LAW.reference_temperature - 1.) * u;
            for q in &cells {
                let r = p.cell[0].abs_diff(q.cell[0]) + p.cell[1].abs_diff(q.cell[1]);
                if r == 1 {
                    w += LAW.interface * (u - q.disorder).powi(2) / 4.;
                }
            }
        }
        assert!((b.phase_storage - w).abs() < 2e-15);
        assert!((b.accounted_energy() - input).abs() < 1e-14);
        assert!(b.entropy_change() + 1e-14 >= old.entropy_change());
        old = b;
    }
    let p: Vec<_> = s.phase_cells().map(|c| c.disorder).collect();
    assert!(p[0] > p[1] && p[1] > p[2] && p[4] == 0.);
    Ok(())
}

fn coupled(dt: f64) -> Result<Sheet> {
    Sheet::uniform(6, 4, Material::REFERENCE, dt)?
        .with_dissipation(Dissipation {
            specific_heat: 0.1,
            conductivity: 0.025,
            ..Dissipation::viscous(0.12)
        })?
        .with_heat_bath(HeatBath {
            surface: 0.002,
            ..Default::default()
        })?
        .with_viscoplasticity(Viscoplasticity::maxwell(4.))?
        .with_annealing(Annealing {
            shear_memory: 0.025,
            activation: 5.,
            ..Default::default()
        })?
        .with_bond_exchange(BondExchange {
            rate: 1. / 120.,
            ..LINKS
        })?
        .with_phase_transition(LAW)?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.03,
            modulus_slope: 2.,
            viscosity_slope: 1.,
        })?
        .with_two_stage_integrator()
}

#[test]
fn optical_stress_opens_a_cold_network_at_fixed_orientation() -> Result {
    let mut s = one()?;
    s.pluck([0., 0.], [0.07, 0.])?;
    s.advance()?;
    assert!(average(&s) > 0.);
    assert_eq!(s.phase_cells().next().unwrap().oriented, [0.5; 2]);
    assert_eq!(s.balance().generated.rearrangement, 0.);
    assert!(s.balance().generated.phase > 0.);
    let before = s.balance();
    let p = average(&s);
    let work = s.absorb_light()?;
    assert_eq!(average(&s), p);
    assert!((s.balance().energy() + work - before.energy()).abs() < 1e-14);
    Ok(())
}

#[test]
fn native_weak_and_frozen_waves_see_the_same_bonds() -> Result {
    let mut s = coupled(0.04)?;
    let pulse = |p| if p == [2, 2] { 1. } else { 0. };
    s.kick_with_work(0, 0.1, pulse)?;
    let mut light = LightProbes::launch(&s, [LightDrag::FULL], 0.0001, pulse)?;
    s.kick_with_work(1, 0.0001, pulse)?;
    for _ in 0..50 {
        light.advance(&mut s)?;
        for p in [[1., 1.], [3., 2.]] {
            assert!(
                (s.at(p).unwrap().light_rate[1] - light.at(&s, p).unwrap().rate[0]).abs() < 1e-15
            );
        }
    }
    assert!(s.balance().generated.phase > 0. && s.balance().generated.rearrangement > 0.);
    for (c, b) in s.phase_cells().zip(s.bond_cells()) {
        assert_eq!(c.cell, b.cell);
        assert_eq!(b.bound, c.oriented.map(|m| (1. - c.disorder) * m));
    }
    let snapshot = s.balance();
    let mut frozen = FrozenOptics::launch(
        &s,
        |_, p| p,
        |_, m, j| m.density() / j,
        0.001,
        |p, _| [pulse(p)],
    )?;
    let mut restored = FrozenOptics::launch_with_bonds(
        &s,
        |_, p| p,
        |_, m, j| m.density() / j,
        |c| s.phase_cells().find(|p| p.cell == c.cell).unwrap().oriented,
        0.001,
        |p, _| [pulse(p)],
    )?;
    for _ in 0..20 {
        frozen.advance()?;
        restored.advance()?;
    }
    assert_ne!(
        frozen.at([2., 2.]).unwrap().rate,
        restored.at([2., 2.]).unwrap().rate
    );
    assert_eq!(snapshot, s.balance());
    Ok(())
}

#[test]
fn coexisting_internal_variables_converge_and_a_failed_step_is_atomic() -> Result {
    let mut previous = 1.;
    for n in [60, 120, 240] {
        let mut s = coupled(4.8 / n as f64)?;
        let input = s.deposit_heat(|[x, _], c| 0.03 * x as f64 * c.capacity)? + 0.1;
        s.kick_with_work(0, 0.1, |p| if p == [2, 1] { 1. } else { 0. })?;
        let mut last = s.balance();
        for _ in 0..n {
            s.advance()?;
            let b = s.balance();
            assert!(b.total_entropy_change() + 1e-12 >= last.total_entropy_change());
            assert!(b.generated.phase >= last.generated.phase);
            assert!(b.momentum[0].hypot(b.momentum[1]) < 1e-13 && b.angular_momentum.abs() < 1e-13);
            last = b;
        }
        let error = (last.accounted_energy() - input).abs();
        assert!(
            error < previous * 0.4,
            "n={n} error={error:e} previous={previous:e}"
        );
        previous = error;
        assert!(
            last.generated.rearrangement > 0. && last.phase_storage > 0. && last.hardening > 0.
        );
        // Force even a half drift to violate the relative transport limit.
        let speed = 2. / s.time_step();
        s.boost(Wind::new(speed, 0.)?)?;
        let mut twin = s.clone();
        let mut probe = LightProbes::launch(&s, [LightDrag::NONE], 0.01, |_| 1.)?;
        assert!(probe.advance(&mut s).is_err());
        assert_eq!(s.tick(), twin.tick());
        assert_eq!(s.balance(), twin.balance());
        assert!(s.phase_cells().eq(twin.phase_cells()));
        for grid in [&mut s, &mut twin] {
            grid.boost(Wind::new(-speed, 0.)?)?;
            grid.advance()?;
        }
        assert!(s.phase_cells().eq(twin.phase_cells()));
        assert_eq!(s.balance(), twin.balance());
    }
    assert!(previous < 2e-6);
    Ok(())
}

#[test]
fn finite_heat_supply_limits_a_reaction_even_just_above_the_spinodal() -> Result {
    let mut s = Sheet::uniform(2, 2, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation {
            specific_heat: 1e-5,
            ..Default::default()
        })?
        .with_bond_exchange(LINKS)?
        .with_phase_transition(LAW)?;
    let supplied = s.deposit_heat(|_, n| 0.12 * n.capacity)?;
    let mut old = s.balance();
    for _ in 0..40 {
        s.advance()?;
        let b = s.balance();
        assert!(b.entropy_change() >= old.entropy_change() - 1e-18);
        assert!((b.energy() - supplied).abs() < 1e-19);
        for x in 0..2 {
            for y in 0..2 {
                assert!(s.thermal_node(x, y).unwrap().temperature_rise() > -1.);
            }
        }
        old = b;
    }
    assert!(average(&s) > 0. && average(&s) < 0.001);
    Ok(())
}

#[test]
fn static_spinodals_agree_with_isolated_cell_after_a_finite_wait() -> Result {
    let spin = LAW.quartic / (3. * 3.0_f64.sqrt() * LAW.entropy);
    for (offset, disordered) in [(-0.001, false), (0.001, true)] {
        // A large but finite capacity keeps the temperature within
        // a few millionths of the initial value without a thermostat.
        let mut s = Sheet::uniform(2, 2, Material::REFERENCE, 0.08)?
            .with_dissipation(Dissipation {
                specific_heat: 1000.,
                ..Default::default()
            })?
            .with_bond_exchange(LINKS)?
            .with_phase_transition(LAW)?;
        s.deposit_heat(|_, n| n.capacity * (LAW.reference_temperature + spin + offset - 1.))?;
        for _ in 0..2500 {
            s.advance()?;
        }
        assert_eq!(average(&s) > 0.5, disordered);
    }
    Ok(())
}
