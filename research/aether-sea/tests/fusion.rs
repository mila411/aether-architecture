//! Live evolution. No prepared history, recorded data or reader.
use aether_sea::{
    continuity::{Inertial, Law, Motion, Relaxation, Response},
    Result,
};

fn law() -> Law {
    Law {
        response: Response::Constant,
        ..Law::default()
    }
}

fn world(zeta: f64) -> Result<Inertial> {
    Inertial::new(
        Motion::ripple(48, law(), 0.01, 0.)?,
        Relaxation {
            time: 1.,
            damping: zeta,
        },
        [0.; 2],
    )
}

fn shape(x: &Inertial) -> Result<(usize, usize)> {
    let islands = x.field().islands(2.5, 512)?;
    Ok((islands.len(), islands.iter().map(|a| a.peaks().len()).sum()))
}

#[test]
fn the_unilluminated_medium_can_develop_a_bridge_and_then_a_single_maximum() -> Result {
    let mut sea = world(0.05)?;
    let mut whole = sea.field().whole();
    let mut now = 0;
    for (end, expected) in [
        (0, (0, 0)),
        (1000, (1, 1)),
        (1500, (2, 2)),
        (2000, (1, 2)),
        (2130, (1, 1)),
        (2240, (1, 2)),
        (2400, (2, 2)),
    ] {
        for _ in now..end {
            whole.follow(sea.step(0.005)?)?;
        }
        now = end;
        assert_eq!(shape(&sea)?, expected);
        assert_eq!(whole.moments(), sea.field().moments());
        assert!(sea.field().minimum(1024)? > -1e-9);
        if expected == (1, 2) {
            let arcs = sea.field().islands(2.5, 512)?;
            assert!(sea.field().light(&arcs[0], 0.32).is_err());
        }
    }
    Ok(())
}

#[test]
fn a_connected_zone_alone_is_a_false_positive() -> Result {
    let mut sea = world(0.075)?;
    let mut bridge = false;
    for k in 1..=4000 {
        sea.step(0.005)?;
        if k >= 1700 && k % 10 == 0 {
            let now = shape(&sea)?;
            bridge |= now == (1, 2);
            assert_ne!(now, (1, 1));
        }
    }
    assert!(bridge);
    Ok(())
}

#[test]
fn restart_requires_only_the_instantaneous_motion_and_two_shared_scalars() -> Result {
    let mut sea = world(0.05)?;
    for _ in 0..2130 {
        sea.step(0.005)?;
    }
    let field = Motion::from_moments(law(), &sea.field().moments(), None)?;
    let mut copy = Inertial::new(field.clone(), sea.response(), sea.state())?;
    let mut stopped = Inertial::new(field, sea.response(), [sea.state()[0], 0.])?;
    for _ in 0..270 {
        sea.step(0.005)?;
        copy.step(0.005)?;
        stopped.step(0.005)?;
    }
    assert_eq!(sea, copy);
    assert_ne!(sea.field(), stopped.field());
    Ok(())
}

#[test]
fn uniform_motion_cannot_grow_a_crest_from_a_spring_alone() -> Result {
    let field = Motion::ripple(32, law(), 0., 0.)?;
    let mut sea = Inertial::new(
        field.clone(),
        Relaxation {
            time: 1.,
            damping: 0.,
        },
        [0.5, 0.],
    )?;
    for _ in 0..200 {
        sea.step(0.005)?;
    }
    assert_eq!(sea.field(), &field);
    let [q, p] = sea.state();
    assert!((q - 0.5 * 1_f64.cos()).abs() < 1e-10 && (p + 0.5 * 1_f64.sin()).abs() < 1e-10);
    Ok(())
}

#[test]
fn a_phase_push_preserves_mass_and_can_be_applied_to_a_passive_piece() -> Result {
    let mut sea = world(0.05)?;
    for _ in 0..1450 {
        sea.step(0.005)?;
    }
    let f = sea.field();
    let a = &f.islands(2.5, 512)?[0];
    let mut piece = f.restrict(a)?;
    let mass = f.inside(a);
    let shift = piece.remap(0.7, |_| 0.25)?;
    assert_eq!(piece.total(), mass);
    assert!((shift - mass * 0.25).abs() < 1e-12);
    for theta in [0., 1., 1.6, 5.] {
        assert!((piece.intensity(theta + 0.25) - f.restrict(a)?.intensity(theta)).abs() < 1e-11);
    }
    let prior = piece.moments();
    assert!(piece.remap(0., |_| f64::NAN).is_err());
    assert_eq!(piece.moments(), prior);
    Ok(())
}

#[test]
fn invalid_states_and_unstable_steps_fail_without_changes() -> Result {
    let mut sea = world(0.05)?;
    assert!(world(-1.).is_err());
    assert!(Inertial::new(
        Motion::ripple(16, Law::default(), 0.1, 0.)?,
        Relaxation::default(),
        [0.; 2]
    )
    .is_err());
    assert!(Inertial::new(
        sea.field().clone(),
        Relaxation {
            time: 0.,
            damping: 1.
        },
        [0.; 2]
    )
    .is_err());
    assert!(Inertial::new(sea.field().clone(), sea.response(), [0., f64::INFINITY]).is_err());
    let original = sea.clone();
    for t in [0., -1., 0.2, 5., f64::NAN] {
        assert!(sea.step(t).is_err());
        assert_eq!(original, sea);
    }
    Ok(())
}
