//! Solver contracts, independent of the recorder's label convention.
use aether_optics::{
    ether::{Cell, Constitution, World},
    matter::{Lattice, Site, Volume},
};

type Check = Result<(), &'static str>;

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a:e} != {b:e} (tolerance {tol:e})");
}

fn moving([x, y, z]: [usize; 3]) -> Cell {
    let r = ((x * 7 + y * 17 + z * 5) as f64).sin();
    let mut c = Cell::rotating(1. + 0.04 * r, 0.5).unwrap();
    c.tip(0.24 * r).unwrap();
    c.site.q[2] = 0.035 * r;
    c.site.w = 0.026 * r;
    c.site.rate = 0.09 * r;
    c.velocity = [0.03 * r, -0.02 * r, 0.04 * r];
    c.displacement = [0.015 * r, 0.011 * r, -0.03 * r];
    c.rest = [0.004 * r, -0.006 * r, 0.005 * r];
    c.heat = 0.02 * r;
    c.disorder = 0.5 + 0.47 * r;
    c
}

fn compare_sites(w: &World, old: &[Site]) {
    assert_eq!(w.cells().len(), old.len());
    for (c, s) in w.cells().iter().zip(old) {
        let t = c.site;
        for (a, b) in
            t.q.into_iter()
                .chain(t.p)
                .chain([t.w, t.rate])
                .zip(s.q.into_iter().chain(s.p).chain([s.w, s.rate]))
        {
            close(a, b, 3e-14);
        }
    }
}

#[test]
fn original_sheet_and_volume_are_frozen_limits() -> Check {
    let mut law = Constitution::default().internal;
    law.cohesion = 0.08;
    let k = Constitution::isolated(law);
    let (n, h, dt) = (7, 0.47, 0.08);
    let mut w2 = World::new([n, n, 1], h, k, |p| Cell {
        site: moving(p).site,
        ..Cell::default()
    })?;
    let mut w3 = World::new([n, n, n], h, k, |p| Cell {
        site: moving(p).site,
        ..Cell::default()
    })?;
    let mut a = w2.cells().iter();
    let mut b = w3.cells().iter();
    let mut sheet = Lattice::from_fn(n, h, law, |_, _| a.next().unwrap().site)?;
    let mut cube = Volume::from_fn(n, h, law, |_| b.next().unwrap().site)?;
    for _ in 0..16 {
        sheet.step(dt)?;
        cube.step(dt)?;
        w2.step(dt)?;
        w3.step(dt)?;
    }
    compare_sites(&w2, sheet.sites());
    compare_sites(&w3, cube.sites());
    close(w2.balance().spin, sheet.balance().spin, 2e-13);
    close(w2.balance().energy(), sheet.balance().energy(), 2e-13);
    close(w3.balance().light, cube.balance().light, 2e-13);
    close(w3.balance().energy(), cube.balance().energy(), 2e-13);
    Ok(())
}

fn conservative() -> Constitution {
    let k = Constitution::default();
    let mut law = Constitution::isolated(k.internal);
    law.internal.cohesion = 0.1;
    law.mass = k.mass;
    law.strain = 1.;
    law.structure = k.structure;
    law.structure.mobility = 0.;
    law
}

#[test]
fn every_kick_is_the_gradient_of_the_reported_energy() -> Check {
    let k = conservative();
    let (h, dt, delta) = (0.63, 0.012, 1e-5);
    let w = World::new([5, 4, 3], h, k, |p| {
        let mut c = moving(p);
        c.site.p = [0.; 3];
        c.site.rate = 0.;
        c.velocity = [0.; 3];
        c
    })?;
    let mut after = w.clone();
    after.step(dt)?;
    for at in [[0, 0, 0], [2, 3, 1]] {
        let c = after.at(at).unwrap();
        let force = c
            .site
            .p
            .into_iter()
            .chain([c.site.rate])
            .chain(c.velocity.map(|v| k.mass * v));
        for (i, impulse) in force.enumerate() {
            let energy = |du| -> Result<f64, &'static str> {
                let mut changed = w.clone();
                changed.intervene(|p, c| {
                    if p == at {
                        match i {
                            0..=2 => c.site.q[i] += du,
                            3 => c.site.w += du,
                            _ => c.displacement[i - 4] += du,
                        }
                    }
                    Ok(())
                })?;
                Ok(changed.balance().energy())
            };
            let measured = (energy(-delta)? - energy(delta)?) / (2. * delta * h.powi(3));
            close(impulse / dt, measured, 1e-8);
        }
    }
    Ok(())
}

fn reverse(w: &mut World) -> Check {
    w.intervene(|_, c| {
        c.site.rate *= -1.;
        c.site.p = c.site.p.map(|v| -v);
        c.velocity = c.velocity.map(|v| -v);
        Ok(())
    })
}

#[test]
fn only_closed_reversible_motion_returns_after_velocity_reversal() -> Check {
    for (law, reversible) in [(conservative(), true), (Constitution::default(), false)] {
        let mut w = World::new([5, 4, 3], 0.8, law, moving)?;
        let before = w.clone();
        let mut entropy = w.balance().entropy;
        for _ in 0..2 {
            let start = w.balance();
            for _ in 0..35 {
                w.step(0.03)?;
                let b = w.balance();
                assert!(b.entropy >= entropy - 2e-14);
                entropy = b.entropy;
                close(b.spin, start.spin, 7e-14);
                for (p, q) in b.momentum.into_iter().zip(start.momentum) {
                    close(p, q, 2e-14);
                }
            }
            reverse(&mut w)?;
        }
        let err = w
            .cells()
            .iter()
            .zip(before.cells())
            .map(|(c, b)| (c.site.w - b.site.w).abs())
            .fold(0., f64::max);
        if reversible {
            assert!(err < 1e-14);
            close(w.balance().energy(), before.balance().energy(), 1e-13);
        } else {
            assert!(err > 0.001);
            assert!(entropy > before.balance().entropy + 0.01);
        }
    }
    Ok(())
}

#[test]
fn finite_heat_budget_and_convergence() -> Check {
    let mut last = f64::INFINITY;
    for n in [24, 48, 96] {
        let mut w = World::new([5, 4, 3], 0.7, Constitution::default(), moving)?;
        let b = w.balance();
        w.advance(n, 1. / n as f64)?;
        let err = (w.balance().energy() - b.energy()).abs();
        assert!(err < last * 0.4, "{n} {err:e} vs {last:e}");
        last = err;
    }
    // Thermal diffusion and radiative exchange with the bath only.
    let k = Constitution::default();
    let mut w = World::new([9, 1, 1], 0.61, k, |[i, _, _]| Cell {
        heat: if i == 4 { 0.02 } else { -0.006 },
        ..Cell::default()
    })?;
    let b = w.balance();
    w.advance(75, 0.1)?;
    close(w.balance().energy(), b.energy(), 1e-15);
    assert!(w.balance().entropy > b.entropy);
    assert!(w.balance().bath < 0.);
    Ok(())
}

#[test]
fn local_torque_preserves_speed_and_cannot_launch_an_instantaneous_wave() -> Check {
    let k = Constitution::default();
    let cell = Cell::rotating(1., 0.5)?;
    let mut w = World::new([61, 1, 1], 1., k, |_| cell)?;
    let before = w.balance();
    let mut unlit = w.clone();
    w.intervene(|[x, _, _], c| if x == 0 { c.tip(0.55) } else { Ok(()) })?;
    close(before.energy(), w.balance().energy(), 1e-14);
    assert!(before.spin > w.balance().spin);
    assert_eq!(w.balance().light, 0.);
    for i in 1..=10 {
        w.step(0.05)?;
        unlit.step(0.05)?;
        // The two local stages have a combined support of at most two links.
        assert_eq!(
            &w.cells()[2 * i + 1..61 - 2 * i],
            &unlit.cells()[2 * i + 1..61 - 2 * i]
        );
    }
    assert!(w.balance().light > 0. && w.balance().motion > 0.);
    assert!(w.balance().heat > 0.);
    Ok(())
}

#[test]
fn image_is_a_continuation_and_has_no_time_or_history() -> Check {
    let mut w = World::new([5, 4, 3], 0.8, Constitution::default(), moving)?;
    w.advance(17, 0.07)?;
    let image = w.freeze();
    let mut restored = World::thaw(&image)?;
    assert_eq!(restored.time(), 0.);
    assert_eq!(restored.balance().bath, 0.);
    assert_eq!(image, restored.freeze());
    w.advance(11, 0.07)?;
    restored.advance(11, 0.07)?;
    assert_eq!(w.freeze(), restored.freeze());
    for n in [0, 10, 222, image.len() - 1] {
        assert!(World::thaw(&image[..n]).is_err());
    }
    let mut damaged = image;
    damaged[234] ^= 1;
    assert!(World::thaw(&damaged).is_err());
    let mut empty = World::new([3, 1, 1], 1., Constitution::default(), |_| Cell::default())?;
    let pristine = empty.freeze();
    empty.advance(11, 0.05)?;
    assert_eq!(pristine, empty.freeze());
    Ok(())
}

#[test]
fn reject_bad_inputs_and_rollback_failed_changes() -> Check {
    let k = Constitution::default();
    for shape in [
        [0, 1, 1],
        [1, 1, 1],
        [3, 1, 3],
        [3, 2, 1],
        [usize::MAX, 5, 1],
    ] {
        assert!(World::new(shape, 1., k, |_| Cell::default()).is_err());
    }
    let mut w = World::new([7, 1, 1], 1., k, |_| Cell::default())?;
    let before = w.freeze();
    for dt in [0., -0.3, 2., f64::NAN] {
        assert!(w.step(dt).is_err());
    }
    assert!(w
        .intervene(|_, c| {
            c.heat = f64::NAN;
            Ok(())
        })
        .is_err());
    assert!(w
        .intervene(|_, c| {
            c.disorder = 1.01;
            Ok(())
        })
        .is_err());
    assert!(w
        .intervene(|_, c| {
            c.rest[2] = 0.4;
            Ok(())
        })
        .is_err());
    assert!(w
        .intervene(|[i, _, _], c| {
            c.heat = 0.1;
            if i == 6 {
                Err("stop")
            } else {
                Ok(())
            }
        })
        .is_err());
    assert_eq!(w.freeze(), before);
    w.intervene(|[x, _, _], c| {
        if x == 2 {
            c.velocity[0] = 100.;
        }
        Ok(())
    })?;
    let trial = w.freeze();
    assert!(w.step(0.1).is_err());
    assert_eq!(trial, w.freeze());
    assert_eq!(w.time(), 0.);
    Ok(())
}

#[test]
fn angular_momentum_has_a_local_continuity_equation() -> Check {
    let k = conservative();
    let mut w = World::new([13, 1, 1], 0.6, k, |[x, _, _]| {
        let mut c = Cell::default();
        c.site.q = [(x as f64).cos(), (0.4 * x as f64).sin(), 0.08];
        c
    })?;
    let h = w.spacing();
    let dt = 0.1;
    let current = (0..13)
        .map(|x| w.link([x, 0, 0], 0).unwrap().spin)
        .collect::<Vec<_>>();
    assert!(w.link([7, 0, 0], 1).is_none());
    w.step(dt)?;
    for (i, c) in w.cells().iter().enumerate() {
        close(
            c.site.spin(),
            dt * (current[(i + 12) % 13] - current[i]) / h,
            2e-15,
        );
    }
    Ok(())
}

#[test]
fn compressed_mass_advects_and_inverted_elements_are_rejected() -> Check {
    let k = Constitution::default();
    let mut w = World::new([5, 5, 1], 1., k, |_| Cell::default())?;
    w.intervene(|[x, y, _], c| {
        if x == 1 {
            c.displacement[0] = -0.5;
        }
        if y == 1 {
            c.displacement[1] = 0.25;
        }
        Ok(())
    })?;
    close(w.density([0, 0, 0]).unwrap(), k.mass / (0.5 * 1.25), 1e-14);
    assert_eq!(w.position([1, 1, 0]), Some([0.5, 1.25, 0.]));
    let before = w.freeze();
    // Both axial stretches remain one. The cross shear flips orientation.
    assert!(w
        .intervene(|[x, y, _], c| {
            c.displacement = [
                if y == 1 { 1.2 } else { 0. },
                if x == 1 { 1.2 } else { 0. },
                0.,
            ];
            Ok(())
        })
        .is_err());
    assert_eq!(before, w.freeze());
    Ok(())
}

#[test]
fn a_weak_exposure_is_resolved_even_at_phase_coexistence() -> Check {
    let k = aether_optics::ether::recorder::Recorder::material();
    let mut w = World::new([7, 1, 1], 1., k, |[x, _, _]| {
        let mut c = Cell::default();
        if x == 0 {
            c.site.w = 1e-19;
        }
        c
    })?;
    let dt = 1. / 12.;
    w.step(dt)?;
    let drive = 0.25 * k.structure.contrast * 1e-38;
    let expected = dt * k.structure.mobility * drive;
    close(w.cells()[1].disorder / expected, 1., 1e-14);
    assert_eq!(w.cells()[2].disorder, 0.);
    assert!(w.cells()[1].heat < 0.);
    Ok(())
}
