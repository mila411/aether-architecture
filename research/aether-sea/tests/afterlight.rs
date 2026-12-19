//! Independent checks of the local transducer, the exact continuous
//! oscillator and the optical budget. No reader or history codes.
use aether_sea::{
    continuity::local::{
        afterlight::{Response, Witness},
        Cell, Law, Medium,
    },
    Result,
};
use std::f64::consts::TAU;

fn source(rate: usize, light: [f64; 2]) -> Result<Medium> {
    Medium::new(
        Law {
            cells: 120,
            radius: 60,
            rate,
            ..Law::default()
        },
        |_| Cell {
            light,
            stored: 0.125,
            ..Cell::default()
        },
    )
}

#[test]
fn capture_spends_only_incoming_light_and_leaves_rays_alone() -> Result {
    let mut a = source(120, [0.3, 0.7])?;
    let mut b = source(120, [0.7, 0.3])?;
    let initial = a.state();
    let mut mask = [0.; 120];
    mask[94] = 0.25;
    let x = Witness::capture(&mut a, &mask)?;
    let y = Witness::capture(&mut b, &mask)?;
    assert_eq!(a.state().history, initial.history);
    assert_eq!(a.cells()[0], initial.cells[0]);
    assert_eq!(a.cells()[94].stored, 0.125);
    assert!((a.budget().light + x.energy() - 1.).abs() < 1e-14);
    for (&m, &n) in x.modes().iter().zip(y.modes()) {
        assert_eq!(m.energy(), n.energy());
        assert_eq!(m.displacement, n.displacement);
        assert_eq!(m.velocity, -n.velocity);
    }
    assert!(x.modes()[94].velocity < 0.);
    let mut dark = a.clone();
    let mut other = a.clone();
    let mut x = x;
    let mut y = y;
    let e = x.radiate(&mut dark, Response::default())?;
    let f = y.radiate(&mut other, Response::default())?;
    assert!(e.emitted > f.emitted);
    assert!((x.energy() + e.emitted - 0.25 / 120.).abs() < 1e-16);
    for i in 0..120 {
        if i != 94 {
            assert_eq!(dark.cells()[i], a.cells()[i]);
        }
    }
    Ok(())
}

#[test]
fn heat_and_radiation_cannot_spend_the_same_motion_twice() -> Result {
    let mut sea = source(240, [0.2, 0.8])?;
    let mut x = Witness::capture(&mut sea, &[1.; 120])?;
    let law = Response {
        loss: 0.25,
        ..Response::default()
    };
    let mut heat = x.hold(law, 2.)?;
    assert!((x.energy() - (-1_f64).exp()).abs() < 1e-14);
    assert_eq!(sea.budget().light, 0.);
    x.reset_phase();
    for _ in 0..240 {
        let tx = x.radiate(&mut sea, law)?;
        heat += tx.heat;
        assert!((sea.budget().light + heat + x.energy() - 1.).abs() < 1e-13);
        assert_eq!(sea.budget().stored, 0.125);
    }
    heat += x.quench();
    assert_eq!(x.quench(), 0.);
    assert_eq!(x.radiate(&mut sea, law)?.emitted, 0.);
    assert!((heat + sea.budget().light - 1.).abs() < 1e-13);
    Ok(())
}

#[test]
fn splitting_converges_to_the_damped_rotor_with_zero_initial_velocity() -> Result {
    // q'' + 2 q' + tau^2 q = 0, p = q' / tau, q(0) = 1.
    let w = (TAU * TAU - 1.).sqrt();
    let t: f64 = 0.75;
    let q = (-t).exp() * ((w * t).cos() + (w * t).sin() / w);
    let p = -(-t).exp() * TAU / w * (w * t).sin();
    let mut previous = f64::INFINITY;
    for rate in [120, 240, 480, 960] {
        let mut sea = source(rate, [0.5; 2])?;
        let mut x = Witness::capture(&mut sea, &[1.; 120])?;
        for _ in 0..rate * 3 / 4 {
            x.radiate(&mut sea, Response::default())?;
        }
        let m = x.modes()[0];
        let error = (m.displacement - q).hypot(m.velocity - p);
        assert!(error < previous / 3.9);
        assert!((sea.budget().light + x.energy() - 1.).abs() < 1e-13);
        previous = error;
    }
    assert!(previous < 2e-6);
    Ok(())
}

#[test]
fn invalid_exposures_and_materials_leave_both_bodies_intact() -> Result {
    let mut sea = source(120, [0.5; 2])?;
    let start = sea.state();
    for mask in [&[0.; 110][..], &[f64::NAN; 120], &[-0.1; 120], &[1.2; 120]] {
        assert!(Witness::capture(&mut sea, mask).is_err());
        assert_eq!(sea.state(), start);
    }
    let mut x = Witness::capture(&mut sea, &[1.; 120])?;
    let initial = x.clone();
    let dark = sea.state();
    let bad = Response {
        radiation: -1.,
        ..Response::default()
    };
    assert!(x.radiate(&mut sea, bad).is_err());
    assert!(x.hold(Response::default(), f64::INFINITY).is_err());
    let mut finer = Medium::new(Law::default(), |_| Cell::default())?;
    assert!(x.radiate(&mut finer, Response::default()).is_err());
    assert_eq!(x, initial);
    assert_eq!(sea.state(), dark);
    Ok(())
}

#[test]
fn a_half_turn_hides_a_reversal_of_both_mechanical_coordinates() -> Result {
    let mut sea = source(120, [0.23, 0.77])?;
    let mut x = Witness::capture(&mut sea, &[1.; 120])?;
    let mut y = x.clone();
    let mut other = sea.clone();
    let law = Response::default();
    y.hold(law, 0.5)?;
    for (a, b) in x.modes().iter().zip(y.modes()) {
        assert!((a.displacement + b.displacement).abs() < 1e-14);
        assert!((a.velocity + b.velocity).abs() < 1e-14);
    }
    for _ in 0..240 {
        let a = x.radiate(&mut sea, law)?;
        let b = y.radiate(&mut other, law)?;
        assert!((a.emitted - b.emitted).abs() < 1e-15);
        sea.step(&[])?;
        other.step(&[])?;
        for (u, v) in sea.cells().iter().zip(other.cells()) {
            assert!((u.intensity() - v.intensity()).abs() < 1e-13);
        }
    }
    Ok(())
}

#[test]
fn a_ceiling_retains_angle_without_filling_an_underpaid_site() -> Result {
    let mut sea = source(120, [0.3, 0.7])?;
    let mut x = Witness::capture(&mut sea, &[1.; 120])?;
    let initial = x.clone();
    let mut limits = [0.25; 120];
    limits[3] = 2.;
    limits[4] = 0.;
    limits[119] = f64::NAN;
    assert!(x.saturate(&limits, false).is_err());
    assert_eq!(x, initial);
    limits[119] = 0.25;
    let heat = x.saturate(&limits, false)?;
    assert!((heat + x.energy() - 1.).abs() < 1e-14);
    assert_eq!(x.modes()[3], initial.modes()[3]);
    assert_eq!(x.modes()[4].energy(), 0.);
    let a = initial.modes()[0];
    let b = x.modes()[0];
    assert!((b.energy() - 0.25).abs() < 1e-15);
    assert!((a.displacement * b.velocity - b.displacement * a.velocity).abs() < 1e-15);
    let mut erased = initial;
    assert_eq!(erased.saturate(&limits, true)?, heat);
    for (m, b) in x.modes().iter().zip(erased.modes()) {
        assert_eq!(b.velocity, 0.);
        assert!((b.energy() - m.energy()).abs() < 1e-15);
    }
    Ok(())
}

#[test]
fn a_passive_trace_requires_optical_drive_and_exact_apertures() -> Result {
    use aether_sea::continuity::local::{afterlight::Trace, Coupling};
    let mut sea = source(120, [0.75, 0.25])?;
    let mixed = Medium::restore(
        Law {
            coupling: Coupling::Neither,
            ..sea.law()
        },
        sea.state(),
    )?;
    assert!(Trace::start(&mixed).is_err());
    let mut audit = Trace::start(&sea)?;
    let gate = [0.25; 120];
    assert!(audit.partition(&sea, &gate).is_err());
    let mut w = Witness::capture(&mut sea, &gate)?;
    assert!(audit.advance(&sea).is_err());
    let mut audit = Trace::start(&sea)?;
    let emitted = w.radiate(&mut sea, Response::default())?.emitted;
    audit.advance(&sea)?;
    assert!(audit.advance(&sea).is_err());
    assert!(audit.partition(&sea, &gate).is_err());
    sea.step(&[])?;
    assert!(audit.partition(&sea, &[1.1; 120]).is_err());
    let (here, flying) = audit.partition(&sea, &gate)?;
    assert!((here - 0.25 * emitted).abs() < 1e-14);
    assert!((flying - 0.75 * emitted).abs() < 1e-14);
    sea.absorb(&gate)?;
    audit.advance(&sea)?;
    sea.step(&[])?;
    let (later, rest) = audit.partition(&sea, &gate)?;
    assert!((here + later + rest - emitted).abs() < 1e-14);
    Ok(())
}
