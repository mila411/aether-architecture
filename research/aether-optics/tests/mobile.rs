//! Conservation and symmetry checks for moving emitters and detectors.
use aether_optics::{
    Dissipation, ElasticSheet, FrozenOptics, LightDrag, LightProbes, Material, MobileBody,
    ThermalFeedback, Wind,
};
type Sheet = ElasticSheet<2>;
type Result<T = ()> = std::result::Result<T, &'static str>;

const BODY: MobileBody = MobileBody {
    mass: 0.8,
    radius: 2.2,
    capacity: 0.4,
    absorption: 2.,
    drag: 0.08,
    conductance: 0.05,
};
const FREE: MobileBody = MobileBody {
    absorption: 0.,
    drag: 0.,
    conductance: 0.,
    ..BODY
};
const X: [f64; 2] = [6., 4.];

fn cold() -> Result<Sheet> {
    Sheet::uniform(13, 9, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::default())?
        .with_two_stage_integrator()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 5e-12 * (1. + a.abs()), "{a} vs {b}");
}

#[test]
fn late_birth_and_departure_neither_copy_nor_delete_light() -> Result {
    let mut s = cold()?;
    s.kick_profile(|[x, _]| if x == 4 { [0.02, -0.01] } else { [0.; 2] })?;
    for _ in 0..32 {
        s.advance()?;
    }
    let before = s.clone();
    let old = s.balance();
    assert!(s.at(X).unwrap().light_rate[0].abs() > 1e-4);
    let id = s.spawn_mobile(BODY, X, [0.2, -0.1])?;
    let b = *s.mobile(id).unwrap();
    assert_eq!(b.born, 32);
    assert_eq!(b.last_absorbed, [0.; 2]);
    assert_eq!(s.balance().optical, old.optical);
    assert_eq!(s.balance().thermal, old.thermal);
    assert_eq!(s.at(X), before.at(X));
    close(s.balance().energy() - old.energy(), b.kinetic());
    close(s.balance().mass - old.mass, BODY.mass);
    let at_birth = s.balance();
    for _ in 0..100 {
        s.advance()?;
    }
    let present = s.balance();
    let snapshot = s.at(X);
    let exit = s.remove_mobile(id)?;
    assert_eq!(s.at(X), snapshot);
    assert!(exit.absorbed > 0. && exit.drag_heat > 0. && exit.released > 0.);
    assert!(exit.position[0] > X[0]);
    close(
        exit.absorbed + exit.drag_heat - exit.released,
        exit.thermal.energy,
    );
    close(present.energy(), s.balance().energy() + exit.energy());
    close(present.angular_momentum, at_birth.angular_momentum);
    close(
        present.angular_momentum,
        s.balance().angular_momentum + exit.angular_momentum(),
    );
    for i in 0..2 {
        close(present.momentum[i], at_birth.momentum[i]);
        close(
            present.momentum[i],
            s.balance().momentum[i] + exit.momentum()[i],
        );
        close(
            exit.momentum()[i] - b.momentum()[i],
            exit.absorption_impulse[i] + exit.drag_impulse[i],
        );
    }
    assert_eq!(s.balance().optical, present.optical);
    assert_eq!(s.mobile_count(), 0);
    let next = s.spawn_mobile(BODY, X, [0.; 2])?;
    assert_ne!(next, id);
    assert!(s.remove_mobile(id).is_err());
    assert_eq!(s.mobile(next).unwrap().absorbed, 0.);
    Ok(())
}

#[test]
fn dark_free_flight_can_leave_the_sheet_without_a_wall_impulse() -> Result {
    let mut s = cold()?;
    let id = s.spawn_mobile(FREE, X, [2., -0.1])?;
    for _ in 0..60 {
        s.advance()?;
    }
    let b = s.mobile(id).unwrap();
    close(b.position[0], 6. + 4.8 * 2.);
    close(b.position[1], 4. - 4.8 * 0.1);
    assert_eq!(s.mobile_rates(id), None);
    assert_eq!(b.absorbed, 0.);
    assert_eq!(s.balance().optical, 0.);
    assert_eq!(s.balance().kinetic, b.kinetic());
    assert!(s.flash_mobile(id, [1., 0.], [1., 0.]).is_err());
    Ok(())
}

#[test]
fn launch_recoil_is_odd_in_tilt_even_in_polarity_and_quadratic_in_strength() -> Result {
    let fire = |tilt: f64, j: f64| -> Result<_> {
        let mut s = cold()?;
        let id = s.spawn_mobile(FREE, X, [0.; 2])?;
        let work = s.flash_mobile(id, [j, 0.], [tilt, 0.])?;
        let b = s.mobile(id).unwrap();
        close(s.balance().energy(), work);
        close(s.balance().momentum[0], 0.);
        close(s.balance().angular_momentum, 0.);
        close(b.emission_impulse[1], 0.);
        close(b.emission_impulse[0], b.momentum()[0]);
        Ok((b.emission_impulse[0], work))
    };
    let (x, work) = fire(0.7, 0.3)?;
    assert!(x < 0. && work > 0.);
    close(x, -fire(-0.7, 0.3)?.0);
    close(x, fire(0.7, -0.3)?.0);
    close(4. * x, fire(0.7, 0.6)?.0);
    close(fire(0., 0.3)?.0, 0.);
    close(work, fire(-0.7, 0.3)?.1);
    Ok(())
}

#[test]
fn travelling_front_pushes_a_cold_absorber_in_the_direction_of_incidence() -> Result {
    let from = |x: usize| -> Result<_> {
        let mut s = cold()?;
        let id = s.spawn_mobile(MobileBody { drag: 0., ..BODY }, X, [0.; 2])?;
        s.kick_with_work(0, 0.035, |p| if p[0] == x { 1. } else { 0. })?;
        for _ in 0..85 {
            s.advance()?;
        }
        let b = s.mobile(id).unwrap();
        assert!(b.absorbed > 0. && b.light_loss > 0.);
        close(b.absorbed, s.balance().generated.body_absorption);
        close(s.balance().momentum[0], 0.);
        close(s.balance().momentum[1], 0.);
        close(s.balance().angular_momentum, 0.);
        Ok(*b)
    };
    let l = from(2)?;
    let r = from(10)?;
    assert!(l.velocity[0] > 0. && l.position[0] > X[0]);
    close(l.velocity[0], -r.velocity[0]);
    close(l.velocity[1], -r.velocity[1]);
    close(l.absorbed, r.absorbed);
    Ok(())
}

#[test]
fn boost_preserves_slip_measurement_and_recoil_in_the_material_frame() -> Result {
    let mut a = cold()?.with_thermal_feedback(ThermalFeedback {
        expansion: 0.02,
        modulus_slope: 0.25,
        viscosity_slope: 0.1,
    })?;
    let id = a.spawn_mobile(BODY, [6.2, 4.1], [0.09, -0.04])?;
    a.pluck([5.7, 3.5], [0.04, -0.02])?;
    let mut b = a.clone();
    b.boost(Wind::new(0.25, -0.07)?)?;
    let flash = |s: &mut Sheet| s.flash_mobile(id, [0.1, 0.2], [0.6, -0.5]);
    close(flash(&mut a)?, flash(&mut b)?);
    for step in 0..=45 {
        let l = a.mobile(id).unwrap();
        let r = b.mobile(id).unwrap();
        close(l.absorbed, r.absorbed);
        close(l.drag_heat, r.drag_heat);
        close(l.released, r.released);
        for (k, u) in [0.25, -0.07].into_iter().enumerate() {
            close(
                a.mobile_rates(id).unwrap()[k],
                b.mobile_rates(id).unwrap()[k],
            );
            close(
                r.position[k] - l.position[k],
                step as f64 * a.time_step() * u,
            );
            close(r.velocity[k] - l.velocity[k], u);
        }
        a.advance()?;
        b.advance()?;
    }
    Ok(())
}

#[test]
fn two_coincident_bodies_share_the_wave_not_the_observer_counter() -> Result {
    let mut s = cold()?;
    // On a single central sample D = 0. In a uniform translation there
    // is no slip. The two transducers have no static optical mass.
    let law = MobileBody {
        radius: 0.4,
        drag: 0.,
        conductance: 0.,
        ..BODY
    };
    let a = s.spawn_mobile(law, X, [0.; 2])?;
    let b = s.spawn_mobile(law, X, [0.; 2])?;
    s.kick_profile(|_| [0.1, 0.2])?;
    let mut budget = [0.; 2];
    let start = s.balance();
    for _ in 0..35 {
        s.advance()?;
        for (total, id) in budget.iter_mut().zip([a, b]) {
            let v = s.mobile(id).unwrap();
            *total += v.last_absorbed.iter().sum::<f64>();
            close(*total, v.absorbed);
            close(v.light_loss, v.absorbed);
            close(v.absorbed, v.thermal.energy);
            close(v.velocity[0], 0.);
        }
        close(budget.iter().sum(), s.balance().generated.body_absorption);
        close(start.mass, s.balance().mass);
    }
    assert!(budget.into_iter().all(|q| q > 0.));
    Ok(())
}

#[test]
fn weak_and_frozen_absorbers_follow_the_small_signal_limit() -> Result {
    let mut base = cold()?;
    let id = base.spawn_mobile(BODY, X, [0.; 2])?;
    let shape = |[x, y]: [usize; 2]| {
        if x == 3 && (2..=6).contains(&y) {
            1.
        } else {
            0.
        }
    };
    let mut actual = base.clone();
    actual.kick_with_work(0, 1e-14, shape)?;
    let mut p = LightProbes::launch(&base, [LightDrag::FULL], 0.01, shape)?;
    let mut f = FrozenOptics::launch(
        &base,
        |_, p| p,
        |_, m, _| m.density(),
        0.01,
        |ij, _| [shape(ij)],
    )?;
    for _ in 0..57 {
        actual.advance()?;
        p.advance(&mut base)?;
        f.advance()?;
        let r = p.node_rate(&base, 6, 4).unwrap()[0];
        close(r, actual.at(X).unwrap().light_rate[0] * 1e6);
        close(r, f.at(X).unwrap().rate[0]);
        assert_eq!(base.balance().energy(), 0.);
        assert_eq!(base.mobile(id).unwrap().absorbed, 0.);
    }
    assert!(actual.mobile(id).unwrap().absorbed > 0.);
    Ok(())
}

#[test]
fn invalid_birth_drive_and_failed_drift_leave_no_partial_exchange() -> Result {
    let mut s = cold()?;
    for x in [f64::NAN, -1., f64::INFINITY] {
        for body in [
            MobileBody { mass: x, ..BODY },
            MobileBody {
                capacity: x,
                ..BODY
            },
            MobileBody { radius: x, ..BODY },
            MobileBody { drag: x, ..BODY },
            MobileBody {
                conductance: x,
                ..BODY
            },
            MobileBody {
                absorption: x,
                ..BODY
            },
        ] {
            assert!(s.spawn_mobile(body, X, [0.; 2]).is_err());
        }
    }
    assert!(s
        .spawn_mobile(MobileBody { mass: 0., ..BODY }, X, [0.; 2])
        .is_err());
    assert!(s.spawn_mobile(BODY, [40., -1.], [0.; 2]).is_err());
    assert_eq!(s.mobile_count(), 0);
    let id = s.spawn_mobile(BODY, X, [0.1, 0.])?;
    s.flash_mobile(id, [0.1, 0.2], [0.5, 0.])?;
    s.advance()?;
    let prev = s.clone();
    for j in [f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(s.flash_mobile(id, [j, 0.], [0.9, 0.]).is_err());
        assert_eq!(s.balance(), prev.balance());
        assert_eq!(s.mobile(id), prev.mobile(id));
    }
    s.impulse([2., 2.], [100., 0.], [0.; 2])?;
    let before = s.clone();
    assert!(s.advance().is_err());
    assert_eq!(s.balance(), before.balance());
    assert_eq!(s.tick(), before.tick());
    assert_eq!(s.mobile(id), before.mobile(id));
    assert_eq!(s.at(X), before.at(X));
    Ok(())
}

#[test]
fn moving_readout_is_the_derivative_of_the_normalized_aperture() -> Result {
    // Independently move every sample and the centre over an infinitesimal
    // straight segment. Renormalize the *displacements* at both endpoints.
    let mut s = cold()?;
    s.pluck_profile(|[x, y]| [0.1 * (x + 0.4 * y).sin(), 0.02 * x * y])?;
    s.impulse([6., 4.], [0.2, -0.14], [-0.03, 0.07])?;
    s.impulse([7., 5.], [-0.09, 0.12], [0.18, 0.02])?;
    let centre = [6.21, 4.19];
    let v = [-0.17, 0.11];
    let id = s.spawn_mobile(BODY, centre, v)?;
    let mean = |time: f64, k: usize| {
        let mut total = 0.;
        let mut norm = 0.;
        for y in 2..=7 {
            for x in 3..=9 {
                let p = [x as f64, y as f64];
                let a = s.at(p).unwrap();
                let d2: f64 = (0..2)
                    .map(|i| (centre[i] + time * v[i] - p[i] - time * a.velocity[i]).powi(2))
                    .sum();
                let w = (1. - d2 / BODY.radius.powi(2)).max(0.).powi(3);
                norm += w;
                total += w * (a.light[k] + time * a.light_rate[k]);
            }
        }
        total / norm
    };
    let h = 1e-5;
    for (k, rate) in s.mobile_rates(id).unwrap().into_iter().enumerate() {
        let measured = (mean(h, k) - mean(-h, k)) / (2. * h);
        assert!((rate - measured).abs() < 5e-10, "{rate} vs {measured}");
    }
    Ok(())
}

#[test]
fn a_sliding_body_can_cross_an_attached_one_and_depart_in_either_order() -> Result {
    let fixed = aether_optics::EmbeddedBody {
        mass: 1.4,
        capacity: 0.7,
        absorption: 0.4,
        conductance: 0.8,
    };
    let mut s = cold()?.with_body([6, 4], fixed, |p| if p == [6, 4] { 1. } else { 0. })?;
    let id = s.spawn_mobile(BODY, [5.6, 4.], [0.19, 0.])?;
    s.flash_mobile(id, [0.08, -0.07], [0.6, -0.3])?;
    let initial = s.balance();
    close(initial.body_mass, fixed.mass + BODY.mass);
    for _ in 0..42 {
        s.advance()?;
    }
    let before = s.balance();
    close(before.momentum[0], initial.momentum[0]);
    close(before.angular_momentum, initial.angular_momentum);
    let mut twin = s.clone();
    let moving = s.remove_mobile(id)?;
    let attached = s.remove_body([6, 4])?;
    assert!(moving.position[0] > 6. && moving.absorbed > 0. && attached.absorbed > 0.);
    close(
        before.energy(),
        s.balance().energy() + moving.energy() + attached.energy(),
    );
    close(
        before.generated.body_absorption,
        moving.absorbed + attached.absorbed,
    );
    close(before.generated.mobile_drag, moving.drag_heat);
    assert_eq!(twin.remove_body([6, 4])?, attached);
    assert_eq!(twin.remove_mobile(id)?, moving);
    assert_eq!(s.balance(), twin.balance());
    Ok(())
}
