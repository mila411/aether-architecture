#![forbid(unsafe_code)]
use aether_toll::{
    contact::{Material, Motion},
    loopback::End,
    Result,
};

#[test]
fn the_stops_are_unilateral_and_pay_once() -> Result<()> {
    let p = Material::default();
    let c = p.contact()?;
    let mut state = Motion::default();
    for a in [-0.5, 0., p.preload / 2.] {
        let s = c.advance(state, [a, 0.], 1. / 256.)?;
        assert_eq!(s.after, state);
        assert_eq!(s.out, [-a, 0.]);
        assert_eq!(s.impact_energy(), 0.);
    }
    let mut hits = vec![];
    for i in 0..256 {
        let r = c.advance(state, [0.5, 0.], 1. / 256.)?;
        if let Some(x) = r.die {
            assert!(x.offset > 0. && x.offset < 1. / 256.);
            assert_eq!(x.energy, p.mass * x.speed * x.speed / 2.);
            hits.push(i);
        }
        state = r.after;
    }
    assert_eq!(hits.len(), 1);
    assert_eq!(state, Motion { x: p.throw, v: 0. });
    let release = c.advance(state, [0., 0.], 1. / 256.)?;
    assert!(release.after.x < state.x && release.after.v < 0.);
    assert!(release.out.iter().all(|a| *a < 0.));
    Ok(())
}

#[test]
fn a_turn_inside_one_strip_cannot_hide_a_collision() -> Result<()> {
    let m = Material {
        mass: 1. / 64.,
        throw: 1. / 128.,
        side: 0.,
        ..Material::default()
    };
    let c = m.contact()?;
    let step = c.advance(Motion { x: 0., v: 6. }, [-8., 0.], 1. / 64.)?;
    let die = step.die.unwrap();
    let seat = step.seat.unwrap();
    assert!(die.offset < seat.offset && seat.offset < 1. / 64.);
    assert!(die.energy > 0. && seat.energy > 0. && step.spread[0] > 0.);
    assert_eq!(step.after, Motion::default());
    assert_eq!(step.peak, m.throw);
    assert!(step.defect.abs() < 1e-12);
    Ok(())
}

#[test]
fn averaging_a_reversal_can_hide_the_entire_excursion() -> Result<()> {
    let m = Material {
        mass: 1. / 64.,
        throw: 1. / 128.,
        side: 0.,
        ..Material::default()
    };
    let step = m
        .contact()?
        .advance(Motion { x: 0., v: 2. }, [-8., 0.], 1. / 64.)?;
    assert!(step.die.is_none() && step.seat.is_some());
    assert!(step.peak > 0. && step.peak < m.throw);
    assert_eq!(step.after, Motion::default());
    assert_eq!(step.out, [8., 0.]);
    assert!(step.spread[0] > 0. && step.defect.abs() < 1e-12);
    Ok(())
}

#[test]
fn resolution_changes_the_variance_not_the_open_body() -> Result<()> {
    for g in [0., 0.5, 1., 2.] {
        let m = Material {
            side: g,
            drag: 0.25,
            ..Material::default()
        };
        let c = m.contact()?;
        let mut last = None;
        let mut old = 1.;
        for n in [64, 128, 256, 512, 1024, 2048] {
            let h = 1. / n as f64;
            let mut x = Motion::default();
            let mut e = 0.;
            let mut lost = 0.;
            let mut phases = vec![];
            for i in 0..3 * n {
                let a = if i < n / 4 { 1. } else { 0. };
                let s = c.advance(x, [a, 0.], h)?;
                assert!(s.defect.abs() < 1e-13);
                if let Some(hit) = s.die.or(s.seat) {
                    phases.push(i as f64 * h + hit.offset);
                }
                e += h * (a * a - s.out[0] * s.out[0] - s.out[1] * s.out[1])
                    - s.drag
                    - s.impact_energy();
                lost += s.spread[0] + s.spread[1];
                x = s.after;
            }
            assert_eq!(phases.len(), 2);
            if let Some(prev) = last {
                let prev: Vec<f64> = prev;
                for j in 0..2 {
                    assert!((phases[j] - prev[j]).abs() < 1e-11);
                }
            }
            last = Some(phases);
            assert!(lost > 0. && lost <= old + 1e-13);
            old = lost;
            assert!((e - lost - m.energy(x)).abs() < 1e-12);
            assert_eq!(x, Motion::default());
        }
    }
    Ok(())
}

#[test]
fn remote_termination_has_no_supply() -> Result<()> {
    for end in [
        End::Clamp,
        End::FREE,
        End::DUMP,
        End::Load(1. / 7.),
        End::Load(31.),
    ] {
        for a in [-1., -0.125, 0., 0.25, 2.] {
            let (b, w) = end.scatter(a)?;
            assert!(w >= 0. && (a * a - b * b - w).abs() < 1e-14);
        }
    }
    Ok(())
}

#[test]
fn reject_unresolved_contacts_and_nonfinite_data() -> Result<()> {
    let m = Material::default();
    assert!(Material { mass: 0., ..m }.contact().is_err());
    assert!(Material {
        stiffness: 8.,
        mass: 1.,
        ..m
    }
    .contact()
    .is_err());
    assert!(Material {
        preload: f64::NAN,
        ..m
    }
    .contact()
    .is_err());
    let c = m.contact()?;
    for (h, a) in [
        (0., 0.),
        (1., 0.),
        (1. / 64., f64::NAN),
        (f64::INFINITY, 0.),
    ] {
        assert!(c.advance(Motion::default(), [a, 0.], h).is_err());
    }
    assert!(c
        .advance(Motion { x: 0., v: -1. }, [0.; 2], 1. / 64.)
        .is_err());
    assert!(End::Load(-0.1).scatter(0.).is_err());
    Ok(())
}
