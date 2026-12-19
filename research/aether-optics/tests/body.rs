//! Independent checks of loading, concurrent losses, finite heat transfer
//! and extraction. No application or receiver logic in these tests.
use aether_optics::{
    Dissipation, ElasticSheet, EmbeddedBody, FrozenOptics, HeatBath, LightDrag, LightProbes,
    Material, ThermalFeedback, Wind,
};
type Sheet = ElasticSheet<2>;
type Result<T = ()> = std::result::Result<T, &'static str>;

const AT: [usize; 2] = [2, 2];
const BODY: EmbeddedBody = EmbeddedBody {
    mass: 2.,
    capacity: 0.2,
    absorption: 1.,
    conductance: 0.1,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 3e-12 * (1. + a.abs()), "{a} vs {b}");
}

fn point(p: [usize; 2]) -> f64 {
    f64::from(u8::from(p == AT))
}

fn sheet() -> Result<Sheet> {
    Sheet::uniform(6, 5, Material::REFERENCE, 0.08)?.with_dissipation(Dissipation::default())
}

#[test]
fn physical_coefficients_support_and_time_are_checked() -> Result {
    assert!(Sheet::uniform(5, 5, Material::REFERENCE, 0.08)?
        .with_body(AT, BODY, point)
        .is_err());
    let mut s = sheet()?;
    for bad in [-1., f64::INFINITY, f64::NAN] {
        for body in [
            EmbeddedBody { mass: bad, ..BODY },
            EmbeddedBody {
                capacity: bad,
                ..BODY
            },
            EmbeddedBody {
                absorption: bad,
                ..BODY
            },
            EmbeddedBody {
                conductance: bad,
                ..BODY
            },
        ] {
            assert!(s.clone().with_body(AT, body, point).is_err());
        }
        assert!(s.clone().with_body(AT, BODY, |_| bad).is_err());
    }
    assert!(s
        .clone()
        .with_body(
            AT,
            EmbeddedBody {
                capacity: 0.,
                ..BODY
            },
            point
        )
        .is_err());
    assert!(s.clone().with_body([3, 2], BODY, point).is_err());
    assert!(s.clone().with_body(AT, BODY, |_| 0.).is_err());
    assert!(s
        .clone()
        .with_body(AT, BODY, point)?
        .with_body([3, 2], BODY, |_| 1.)
        .is_err());
    assert!(s.remove_body(AT).is_err());
    assert!(s.heat_body(AT, 0.2).is_err());
    s = s.with_body(AT, BODY, point)?;
    let before = s.body(AT);
    for work in [-1., f64::INFINITY, f64::NAN, f64::MAX] {
        assert!(s.heat_body(AT, work).is_err());
        assert_eq!(before, s.body(AT));
    }
    s.advance()?;
    assert!(s
        .with_body([1, 1], BODY, |p| if p == [1, 1] { 1. } else { 0. })
        .is_err());
    Ok(())
}

#[test]
fn translational_and_optical_impulses_see_the_same_added_mass() -> Result {
    let mut s = sheet()?.with_body(AT, BODY, |p| 97. * point(p))?;
    let expected_mass = 3.;
    close(s.node_mass(2, 2).unwrap(), expected_mass);
    close(s.balance().mass, 22.);
    close(s.balance().body_mass, 2.);
    s.impulse([2., 2.], [0.6, -0.3], [0.9, 0.3])?;
    let local = s.at([2., 2.]).unwrap();
    close(local.velocity[0], 0.2);
    close(local.velocity[1], -0.1);
    close(local.light_rate[0], 0.3);
    close(local.light_rate[1], 0.1);
    close(local.material.density(), 1.);
    let b = s.body(AT).unwrap();
    close(b.transverse_momentum[0], 0.6);
    close(b.momentum[1], -0.2);
    close(b.kinetic, 0.05);
    close(b.optical, 0.1);
    close(b.energy(), 0.15);
    Ok(())
}

#[test]
fn exact_absorption_splits_two_bands_between_host_and_body() -> Result {
    // Body mass and friction in proportion to the bare lumped masses.
    // The velocity stays uniform. All spring gradients vanish. Combined
    // mass = 3, friction = 0.5 + 2.5, so rates decay as exp(-t).
    let bare = Sheet::uniform(2, 2, Material::REFERENCE, 0.08)?.with_dissipation(Dissipation {
        absorption_rate: 0.5,
        ..Default::default()
    })?;
    let mut s = bare.clone().with_body(
        [0, 0],
        EmbeddedBody {
            absorption: 2.5,
            conductance: 0.,
            ..BODY
        },
        |[x, y]| bare.node_mass(x, y).unwrap(),
    )?;
    s.kick_profile(|_| [2., -1.])?;
    let initial = s.balance().energy();
    close(initial, 7.5);
    close(s.absorption_power(1, 0).unwrap()[0], 4.);
    let mut mode_sum = [0.; 2];
    for k in 1..=37 {
        s.advance()?;
        let t = k as f64 * s.time_step();
        let loss = initial * -(-2. * t).exp_m1();
        let b = s.body([0, 0]).unwrap();
        for (sum, q) in mode_sum.iter_mut().zip(b.last_absorbed) {
            *sum += q;
        }
        close(s.at([0., 0.]).unwrap().light_rate[0], 2. * (-t).exp());
        close(s.balance().generated.absorption, loss / 6.);
        close(s.balance().generated.body_absorption, loss * 5. / 6.);
        close(s.balance().generated.total(), loss);
        close(s.balance().body_thermal, b.absorbed);
        close(b.absorbed, loss * 5. / 6.);
        close(b.released, 0.);
        close(mode_sum[0], 4. * mode_sum[1]);
        close(mode_sum[0] + mode_sum[1], b.absorbed);
        close(s.balance().energy(), initial);
    }
    let old = s.balance().generated;
    s.remove_body([0, 0])?;
    close(
        s.absorption_power(1, 0).unwrap()[0],
        2. * (-2. * 37. * s.time_step()).exp() / 3.,
    );
    s.advance()?;
    assert!(s.balance().generated.absorption > old.absorption);
    assert_eq!(s.balance().generated.body_absorption, old.body_absorption);
    Ok(())
}

#[test]
fn two_calorimeters_match_the_analytic_relaxation_in_both_directions() -> Result {
    for hot in [true, false] {
        let mut s = sheet()?.with_body(AT, BODY, point)?;
        if hot {
            s.heat_body(AT, 0.12)?;
        } else {
            s.deposit_heat(|p, _| 0.12 * point(p))?;
        }
        let mut entropy = s.balance().entropy_change();
        let delta = if hot { 0.6 } else { -0.12 };
        for k in 1..=64 {
            s.advance()?;
            let b = s.body(AT).unwrap();
            let th = s.thermal_node(2, 2).unwrap();
            let t = k as f64 * s.time_step();
            close(
                b.thermal.temperature_rise() - th.temperature_rise(),
                delta * (-0.6 * t).exp(),
            );
            close(b.thermal.energy, b.supplied - b.released);
            assert_eq!(b.released > 0., hot);
            let balance = s.balance();
            close(balance.thermal, 0.12);
            close(balance.energy(), 0.12);
            close(balance.generated.total(), 0.);
            assert!(balance.entropy_change() >= entropy - 1e-14);
            entropy = balance.entropy_change();
            close(balance.availability(), balance.energy() - entropy);
        }
    }
    Ok(())
}

fn patch([x, y]: [usize; 2]) -> f64 {
    let d = x.abs_diff(2) + y.abs_diff(2);
    (2_f64 - d as f64).max(0.)
}

#[test]
fn removing_a_hot_moving_patch_has_an_explicit_open_system_budget() -> Result {
    let bare = sheet()?
        .with_heat_bath(HeatBath {
            surface: 0.02,
            ..Default::default()
        })?
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.02,
            modulus_slope: 0.4,
            viscosity_slope: 0.,
        })?;
    let mut s = bare
        .clone()
        .with_body(AT, BODY, patch)?
        .with_body([4, 3], BODY, |p| if p == [4, 3] { 1. } else { 0. })?;
    s.boost(Wind::new(0.2, -0.1)?)?;
    s.impulse([2., 2.], [0.08, -0.01], [0.25, -0.05])?;
    s.heat_body(AT, 0.07)?;
    let initial = s.balance();
    for _ in 0..17 {
        s.advance()?;
    }
    let old = s.clone();
    let before = s.balance();
    let b = s.remove_body(AT)?;
    let after = s.balance();
    assert_eq!(old.body(AT), Some(b));
    assert_ne!(b.position, [2., 2.]);
    assert!(b.absorbed > 0. && b.released > 0. && b.optical > 0.);
    close(b.thermal.energy, b.absorbed + b.supplied - b.released);
    close(before.energy(), after.energy() + b.energy());
    close(
        before.total_entropy_change(),
        after.total_entropy_change() + b.entropy_change(),
    );
    close(before.mass, after.mass + b.body.mass);
    close(
        before.angular_momentum,
        after.angular_momentum + b.angular_momentum,
    );
    close(initial.angular_momentum, before.angular_momentum);
    for i in 0..2 {
        close(initial.momentum[i], before.momentum[i]);
        close(before.momentum[i], after.momentum[i] + b.momentum[i]);
    }
    assert_eq!(s.tick(), old.tick());
    assert_eq!(s.body([4, 3]), old.body([4, 3]));
    assert_eq!(before.generated, after.generated);
    assert_eq!(s.at(b.position), old.at(b.position));
    for x in 0..6 {
        for y in 0..5 {
            assert_eq!(s.thermal_node(x, y), old.thermal_node(x, y));
            if [x, y] != [4, 3] {
                assert_eq!(s.node_mass(x, y), bare.node_mass(x, y));
            }
        }
    }
    assert!(s.remove_body(AT).is_err());
    assert_eq!(s.balance(), after);
    s.advance()?;
    Ok(())
}

#[test]
fn full_drag_and_frozen_pulses_see_the_body_without_heating_it() -> Result {
    let mut s = sheet()?
        .with_body(AT, BODY, patch)?
        .with_two_stage_integrator()?;
    let mut f = FrozenOptics::launch(&s, |_, p| p, |_, m, _| m.density(), 0.2, |p, _| [point(p)])?;
    let mut probe = LightProbes::launch(&s, [LightDrag::FULL], 0.2, point)?;
    let mut actual = s.clone();
    actual.kick_with_work(0, 2e-13, point)?;
    for _ in 0..48 {
        probe.advance(&mut s)?;
        f.advance()?;
        actual.advance()?;
        close(s.balance().energy(), 0.);
        close(s.body(AT).unwrap().absorbed, 0.);
        for [x, y] in [[2, 2], [3, 2], [4, 4]] {
            let p = [x as f64, y as f64];
            let rate = probe.node_rate(&s, x, y).unwrap()[0];
            close(rate, f.at(p).unwrap().rate[0]);
            close(rate, actual.at(p).unwrap().light_rate[0] * 1e6);
            close(
                probe.absorption_power(&s, x, y).unwrap()[0],
                f.absorption_power(x, y).unwrap()[0],
            );
            close(
                f.node_kinetic(x, y).unwrap()[0],
                0.5 * s.node_mass(x, y).unwrap() * rate * rate,
            );
        }
    }
    assert!(actual.body(AT).unwrap().absorbed > 0.);
    Ok(())
}

#[test]
fn failure_after_heat_exchange_cannot_commit_a_partial_step() -> Result {
    let mut s = sheet()?
        .with_thermal_feedback(ThermalFeedback {
            modulus_slope: 1.,
            ..Default::default()
        })?
        .with_body(
            AT,
            EmbeddedBody {
                conductance: 100.,
                ..BODY
            },
            point,
        )?;
    s.heat_body(AT, 100.)?;
    s.impulse([2., 2.], [0., 0.], [0.1, 0.])?;
    let before = s.clone();
    let mut p = LightProbes::launch(&s, [LightDrag::FULL], 0.2, point)?;
    assert!(p.advance(&mut s).is_err());
    assert_eq!(s.balance(), before.balance());
    assert_eq!(s.body(AT), before.body(AT));
    assert_eq!(s.tick(), 0);
    assert_eq!(p.tick(), 0);
    // Remove the cause and try again from both histories.
    let mut other = before;
    s.remove_body(AT)?;
    other.remove_body(AT)?;
    p.advance(&mut s)?;
    other.advance()?;
    assert_eq!(s.balance(), other.balance());
    Ok(())
}

#[test]
fn the_inclusion_takes_only_its_share_of_a_new_pulse() -> Result {
    // Nine points under a product tent. At unit host density the work
    // weights of host and body are sum(h²)=9/4 and sum(h³)=25/16.
    let hat = |[x, y]: [usize; 2]| {
        let ramp = |i: usize| (1. - 0.5 * i.abs_diff(2) as f64).max(0.);
        ramp(x) * ramp(y)
    };
    let mut s = sheet()?.with_body(AT, EmbeddedBody { mass: 4., ..BODY }, hat)?;
    s.kick_with_work(0, 0.24, hat)?;
    let exported = s.remove_body(AT)?;
    close(exported.energy() / 0.24, 25. / 61.);
    close(s.balance().optical / 0.24, 36. / 61.);
    close(s.balance().generated.total(), 0.);
    assert_eq!(s.tick(), 0);
    Ok(())
}
