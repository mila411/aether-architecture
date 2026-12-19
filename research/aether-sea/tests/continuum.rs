use aether_sea::{
    continuum::{Constraint, Gravity, Mesh, Model, Reaction, World},
    prepare, Axes, Law, Result, Sea, Shear, Turn,
};
use std::f64::consts::TAU;

fn empty(n: usize) -> Result<Sea> {
    Sea::new([n; 2], 1., Law::default().conservative(), |_, _| {
        Turn::default()
    })
}

#[test]
fn elliptic_solution_and_helmholtz_projections_resolve_even_nyquist_modes() -> Result {
    let m = Mesh::new(16, 0.63)?;
    let (k, h) = (TAU / 16., m.h());
    let mut signal = vec![];
    let mut v = vec![];
    for i in 0..m.cells() {
        let [x, y] = m.point(i).map(|x| x / h);
        signal.push(0.3 + (x * k + 2. * y * k).sin() + 0.2 * (8. * y * k).cos());
        v.push([
            1. + (3. * k * x).cos() + 0.1 * (k * y * 8.).cos(),
            (k * x + y * k).sin(),
        ]);
    }
    let answer = m.inverse(&signal, [0.; 2])?;
    for (i, &p) in answer.iter().enumerate() {
        let [x, y] = m.point(i).map(|x| x / h);
        let q = (4. / h.powi(2)) * ((k / 2.).sin().powi(2) + k.sin().powi(2));
        let exact = -(x * k + 2. * y * k).sin() / q - 0.2 * (8. * y * k).cos() * h * h / 4.;
        assert!((exact - p).abs() < 2e-13);
    }
    let before = m.measure(&v)?;
    let mut a = v.clone();
    let mut b = v.clone();
    let work = m.project(&mut a, Constraint::Solenoidal)?;
    m.project(&mut b, Constraint::Potential)?;
    let after = m.measure(&a)?;
    assert!(after.divergence < 1e-13 && m.measure(&b)?.curl < 1e-13);
    assert!((before.curl - after.curl).abs() < 1e-13);
    assert!((work / m.cells() as f64 + after.rms.powi(2) - before.rms.powi(2)).abs() < 1e-13);
    for i in 0..m.cells() {
        for j in 0..2 {
            assert!((v[i][j] - a[i][j] - b[i][j] + before.mean[j]).abs() < 2e-14);
        }
    }
    m.project(&mut a, Constraint::Potential)?;
    assert!(a
        .iter()
        .all(|p| (p[0] - 1.).abs() < 2e-14 && p[1].abs() < 2e-14));
    Ok(())
}

#[test]
fn gravity_requires_an_explicit_choice_of_background() -> Result {
    let build = |gravity| {
        World::new(
            empty(16).unwrap(),
            Model {
                gravity,
                ..Model::default()
            },
            |_| ([0.; 2], [0.; 2]),
        )
    };
    assert!(build(Gravity::Literal(0.01)).is_err());
    let mut w = build(Gravity::Contrast(0.01))?;
    assert_eq!(w.budget()?.removed_density, 1.);
    let original = w.freeze();
    w.advance(20, 0.02)?;
    assert_eq!(original, w.freeze());
    Ok(())
}

fn instrument(reaction: Reaction) -> Result<World> {
    let s = Shear {
        density: 0.25,
        rigidity: 0.49,
        tau: 4.,
        axes: Axes::All,
        thinning: Some(0.02),
    };
    let sea = prepare::single(
        16,
        16.,
        Law::default().conservative().with_shear(s),
        0.69,
        0.25,
        0.08,
    )?;
    World::new(
        sea,
        Model {
            gravity: Gravity::Contrast(0.03),
            dilation: 0.1,
            drag: 0.06,
            induction: 0.7,
            reaction,
            ..Model::default()
        },
        |[x, y]| {
            (
                [0.05 * (x * TAU / 16.).sin(), 0.],
                [0.12, 0.03 * (y * TAU / 16.).cos()],
            )
        },
    )
}

#[test]
fn frame_has_no_hidden_history_and_failed_steps_are_atomic() -> Result {
    let mut w = instrument(Reaction::Mutual)?;
    w.advance(5, 0.03)?;
    let bytes = w.freeze();
    let restore = |v: &[u8]| World::thaw(w.mesh(), w.sea().law(), w.model(), v);
    assert_eq!(bytes.len(), 16 * 16 * 192);
    let mut bad = bytes.clone();
    bad[bytes.len() - 8..].copy_from_slice(&f64::NAN.to_le_bytes());
    assert!(restore(&bad).is_err() && restore(&bytes[8..]).is_err());
    let mut other = restore(&bytes)?;
    assert_eq!(w, other);
    assert!(other.step(10.).is_err());
    assert_eq!(w, other);
    w.advance(8, 0.03)?;
    for _ in 0..8 {
        other.step(0.03)?;
    }
    assert_eq!(w, other);
    Ok(())
}

#[test]
fn both_contacts_close_the_energy_ledger_but_only_one_returns_momentum() -> Result {
    for k in [Reaction::Mutual, Reaction::Clamped] {
        let mut old = f64::INFINITY;
        for n in [20, 40, 80] {
            let mut w = instrument(k)?;
            let e = w.budget()?.energy;
            let b = w.advance(n, 0.8 / n as f64)?;
            let r = b.residual(e, w.budget()?.energy).abs() / e;
            assert!(b.heat > 0. && b.contact_heat > 0. && b.material[0].abs() > 1e-4);
            if k == Reaction::Mutual {
                assert_eq!(b.work, 0.);
                for (a, c) in b.material.into_iter().zip(b.support) {
                    assert!((a + c).abs() < 1e-14);
                }
            } else {
                assert_eq!(b.support, [0.; 2]);
                assert!(b.work.abs() > 1e-5);
            }
            assert!(r < old * 0.36);
            old = r;
        }
        assert!(old < 1e-5);
    }
    Ok(())
}

#[test]
fn no_hidden_longitudinal_motion_under_pressure() -> Result {
    let law = Model {
        constraint: Constraint::Solenoidal,
        dilation: 0.12,
        drag: 0.15,
        ..Model::default()
    };
    let s = prepare::single(16, 16., Law::default().conservative(), 0.69, 0.25, 0.)?;
    let mut w = World::new(s, law, |_| ([0.; 2], [0.; 2]))?;
    let b = w.advance(24, 0.025)?;
    let e = w.budget()?;
    assert!(e.flow.curl > 1e-5 && e.flow.divergence < 1e-12);
    assert!(e.compression < 1e-24 && b.rejected > 0.);
    Ok(())
}

#[test]
fn reversing_wind_and_the_instrument_is_a_symmetry_only_with_centred_faces() -> Result {
    use aether_sea::continuum::Registration;
    let run = |sign: f64, registration| -> Result<World> {
        let m = Model {
            registration,
            gravity: Gravity::Contrast(0.04),
            drag: 0.05,
            induction: 0.6,
            dilation: 0.15,
            ..Model::default()
        };
        // The compact profile leaves the point at -L/2 fixed under
        // reflection. A phase ramp on a nonzero tail would not.
        let seed = prepare::pair(
            [16; 2],
            1.,
            Law::default().conservative(),
            [0.; 2],
            [0.15 * sign, 0.],
            0.07,
            false,
        )?;
        let mut w = World::new(seed, m, |_| ([0.; 2], [sign * 0.2, 0.]))?;
        w.advance(12, 0.04)?;
        Ok(w)
    };
    for tag in [Registration::Centred, Registration::Forward] {
        let a = run(1., tag)?;
        let b = run(-1., tag)?;
        let mut peak = 0f64;
        for (i, c) in a.sea().samples().iter().enumerate() {
            let r = b.sea().at((16 - i % 16) % 16, i / 16).unwrap();
            for (x, y) in c.n.iter().zip(&r.n) {
                peak = peak.max((x - y).abs());
            }
        }
        if tag == Registration::Centred {
            assert!(peak < 1e-12, "{peak}");
        } else {
            assert!(peak > 1e-6, "{peak}");
        }
    }
    Ok(())
}

#[test]
fn external_dipole_is_local_until_an_elliptic_constraint_is_applied() -> Result {
    for constraint in [
        Constraint::Free,
        Constraint::Solenoidal,
        Constraint::Potential,
        Constraint::Both,
    ] {
        let mut w = World::new(
            empty(16)?,
            Model {
                constraint,
                ..Model::default()
            },
            |_| ([0.; 2], [0.; 2]),
        )?;
        let initial = w.freeze();
        let work = w.impulse(|[x, y]| {
            let u = x + 0.5;
            if u.abs() < 1. && y == 0. {
                [0.12 * u, 0.]
            } else {
                [0.; 2]
            }
        })?;
        let b = w.budget()?;
        assert!((b.energy - work).abs() < 1e-14);
        assert!(b.flow.mean[0].abs() < 1e-14);
        let outside = w.site_velocity()?[9][0].abs();
        if matches!(constraint, Constraint::Free | Constraint::Both) {
            assert_eq!(outside, 0.);
        } else {
            assert!(outside > 1e-6);
        }
        assert_eq!(work == 0., constraint == Constraint::Both);
        assert_ne!(initial, w.freeze());
        let state = w.clone();
        assert!(w.impulse(|_| [f64::INFINITY, 0.]).is_err());
        assert_eq!(state, w);
    }
    Ok(())
}

#[test]
fn heat_contact_conserves_energy_and_leaves_the_uniform_current_untouched() -> Result {
    use aether_sea::continuum::{Region, Reservoir};
    for c in [
        Constraint::Free,
        Constraint::Solenoidal,
        Constraint::Potential,
        Constraint::Both,
    ] {
        let mut w = World::new(
            empty(8)?,
            Model {
                constraint: c,
                ..Model::default()
            },
            |_| ([0.; 2], [0.2, -0.04]),
        )?;
        let mut r = Reservoir::new(0.6, 37)?;
        let start = w.budget()?;
        let e = start.energy + r.energy();
        let old = r;
        assert!(r.absorb(-1.).is_err() && r.absorb(f64::NAN).is_err());
        assert_eq!(old, r);
        for turn in 0..12 {
            r.sweep(
                &mut w,
                if turn == 0 {
                    Region::Single
                } else {
                    Region::Whole
                },
            )?;
            let b = w.budget()?;
            assert!((b.energy + r.energy() - e).abs() < 1e-12);
            for j in 0..2 {
                assert!((start.flow.mean[j] - b.flow.mean[j]).abs() < 1e-14);
            }
            if matches!(c, Constraint::Solenoidal | Constraint::Both) {
                assert!(b.flow.divergence < 1e-13);
            }
            if matches!(c, Constraint::Potential | Constraint::Both) {
                assert!(b.flow.curl < 1e-13);
            }
        }
        assert_eq!(r == old, c == Constraint::Both);
    }
    Ok(())
}

fn charged(mass: f64, neutral: bool) -> Result<World> {
    let law = Law::default().conservative().with_shear(Shear {
        density: 0.25 * mass,
        rigidity: mass,
        tau: 2.,
        thinning: Some(1.6e-5),
        axes: Axes::All,
    });
    let mut s = Sea::new([16; 2], 1., law, |i, j| {
        let mut t = Turn::default();
        let first = (i, j) == (6, 6);
        if first || (i, j) == (10, 10) {
            t.n = [0.6, 0., 0., 0., 0.8];
            t.p[1] = if first || !neutral { 0.5 } else { -0.5 };
        }
        t
    })?;
    prepare::excite(&mut s, |i, j| {
        (0., if (i, j) == (6, 6) { 0.002 } else { 0. })
    })?;
    World::new(
        s,
        Model {
            gravity: Gravity::Contrast(0.008 / mass),
            dilation: 0.09,
            induction: 0.4,
            drag: 0.012,
            ..Model::default()
        },
        |_| ([0.; 2], [0.25, 0.]),
    )
}

#[test]
fn moving_field_changes_phases_without_altering_the_charges() -> Result {
    let mut single = charged(1., false)?;
    let before = single.clone();
    assert!(single.field_pulse([0.; 2], 0.65, 0.1).is_err());
    assert_eq!(single, before);
    let original = charged(1., true)?;
    let mut moving = original.clone();
    for (v, k, dt) in [(2., 0.65, 0.1), (0., f64::NAN, 0.1), (0., 0.65, 0.)] {
        assert!(moving.field_pulse([v, 0.], k, dt).is_err());
        assert_eq!(moving, original);
    }
    let mut fixed = original.clone();
    let rest = fixed.field_pulse([0.; 2], 0.65, 0.1)?;
    assert_eq!(rest.peak_b, 0.);
    assert!((rest.electric_torque + rest.magnetic_torque).abs() < 1e-16);
    let probe = moving.field_pulse([0.4, 0.], 0.65, 0.1)?;
    assert!(probe.peak_b > 0. && probe.energy > 0.);
    assert!((probe.electric_torque + probe.magnetic_torque).abs() > 1e-9);
    assert!(probe.force[0].hypot(probe.force[1]) < 1e-14);
    assert_ne!(moving.freeze(), original.freeze());
    let mut backwards = original.clone();
    backwards.field_pulse([-0.4, 0.], 0.65, 0.1)?;
    assert_eq!(backwards, moving);
    for (a, b) in moving.sea().samples().iter().zip(original.sea().samples()) {
        assert!((a.spin() - b.spin()).abs() < 1e-14);
    }
    Ok(())
}

#[test]
fn scale_equivalence_is_in_the_live_dynamics_before_observation() -> Result {
    use aether_sea::continuum::{Region, Reservoir};
    let trial = |mass: f64, charge: f64| -> Result<(World, Reservoir)> {
        let mut w = charged(mass, true)?;
        let mut r = Reservoir::new(mass * 0.01, 211)?;
        w.field_pulse([-0.25, 0.], charge, 0.18)?;
        for _ in 0..4 {
            let b = w.advance(4, 0.04)?;
            r.absorb(b.heat + b.rejected)?;
            r.sweep(&mut w, Region::Whole)?;
        }
        Ok((w, r))
    };
    let (a, x) = trial(1., 0.65)?;
    let (b, y) = trial(4., 0.325)?;
    assert_ne!(a, b);
    assert_eq!(a.freeze(), b.freeze());
    assert_eq!(a.budget()?.energy * 4., b.budget()?.energy);
    assert_eq!(x.energy() * 4., y.energy());
    assert_ne!(trial(4., 0.65)?.0.freeze(), a.freeze());
    Ok(())
}

#[test]
fn excitation_keeps_preexisting_stress_memory_until_released() -> Result {
    let mut s = charged(1., true)?.sea().clone();
    let snapshot = s.freeze();
    assert!(prepare::excite(&mut s, |i, _| (0.1, if i == 11 { f64::NAN } else { 0. })).is_err());
    assert_eq!(s.freeze(), snapshot);
    prepare::excite(&mut s, |i, j| (if (i, j) == (0, 0) { 0.1 } else { 0. }, 0.))?;
    let stored = s.budget().shear;
    assert!(stored > 0.);
    assert!((s.release_shear() - stored).abs() < 1e-12);
    assert_eq!(s.budget().shear, 0.);
    Ok(())
}

#[test]
fn releasing_forbidden_momentum_has_an_explicit_energy_price() -> Result {
    use aether_sea::continuum::Release;
    for c in [Constraint::Solenoidal, Constraint::Both] {
        let mut w = World::new(
            empty(16)?,
            Model {
                constraint: c,
                ..Model::default()
            },
            |_| ([0.; 2], [0.; 2]),
        )?;
        let old = w.clone();
        let f = |x: f64, y: f64| if x == 0. && y == 0. { 0.25 } else { 0. };
        let drive = w.impulse(|[x, y]| [f(x + 1., y) - f(x, y), f(x, y + 1.) - f(x, y)])?;
        assert!(drive.abs() < 1e-28);
        assert_ne!(old.freeze(), w.freeze());
        w.advance(3, 0.025)?;
        assert_eq!(old.sea().freeze(), w.sea().freeze());
        assert!(w.budget()?.flow.rms < 1e-14);
        let mut held = w.clone();
        let work = held.release(Release::Velocity)?;
        assert!(work.abs() < 1e-28 && held.budget()?.kinetic < 1e-28);
        let energy = w.budget()?.energy;
        let cost = w.release(Release::Canonical)?;
        assert!((cost - 0.125).abs() < 1e-14);
        assert!((w.budget()?.energy - energy - cost).abs() < 1e-14);
        assert_eq!(w.release(Release::Velocity)?, 0.);
        assert!(w.budget()?.flow.divergence > 1e-3);
    }
    Ok(())
}
