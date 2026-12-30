#![forbid(unsafe_code)]
use aether_skein::{
    joint::{prepare, read},
    optical,
    press::{Press, Response, RESPONSES},
    probe::{Keep, PER_ARM},
    Chamber, Result, B,
};

fn same(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-9, "{x} against {y}")
}
fn work() -> Result<f64> {
    Ok(0.5 * optical()?.powi(2))
}
fn probe(w: &Chamber) -> Result<(Chamber, bool)> {
    let r = read(w, Keep::Whole, Press::speed_for(w, work()?)?, 32)?;
    same(r.cost.impulse, work()?);
    same(r.cost.exported, 0.);
    let m = w.materials()[B];
    assert!((2. * m.shear * r.after.total().mechanical).sqrt() < m.limit / (1. + m.weaker));
    assert_eq!(r.slide.is_some(), r.slide_work > 0.);
    Ok((r.after, r.slide.is_some()))
}
#[test]
fn shape_outlives_equal_heat_but_homogenization_loses_it() -> Result<()> {
    let mut uniform = Vec::new();
    for c in [-1, 1] {
        let (w, _) = prepare(-1, c, 2, "warm", 16., 64)?;
        assert!(w.radius().iter().all(|a| *a < 0.01));
        let controlled = read(&w, Keep::Level, 5.5625, 8)?;
        let flat = read(&w, Keep::Flat, 5.5625, 8)?;
        for r in [&controlled, &flat] {
            same(r.cost.before - r.cost.exported, 2. * PER_ARM);
            same(r.cost.impulse, 0.5 * 5.5625_f64.powi(2));
        }
        assert_eq!(controlled.book.offset[B].peak > 1., c == 1);
        uniform.push(flat.after);
    }
    assert_eq!(uniform[0].heads(), uniform[1].heads());
    assert_eq!(uniform[0].sections(), uniform[1].sections());
    Ok(())
}
#[test]
fn paid_or_removed_the_energy_has_to_balance() -> Result<()> {
    let (w, _) = Response::Mild.press().write(2, "lag", [-1, 1], 16)?;
    let original = w.clone();
    for mode in [
        Keep::Whole,
        Keep::NoPathHeat,
        Keep::PathHeat,
        Keep::Pads,
        Keep::None,
        Keep::Motion,
        Keep::Both,
        Keep::Local,
        Keep::Together,
        Keep::NoEnds,
        Keep::Mixed,
        Keep::Reversed,
        Keep::FixedRate,
        Keep::FixedLength,
        Keep::Inert,
    ] {
        let (mut r, cost) = w.probe(mode, -2.75)?;
        assert!(cost.exported >= 0.);
        same(
            w.total().energy() + cost.impulse,
            r.total().energy() + cost.exported,
        );
        let mut audit = aether_skein::lab::Audit::new(&r);
        for _ in 0..512 {
            audit.see(&r.advance()?)
        }
        audit.check(&r)?;
    }
    assert_eq!(w.sections(), original.sections());
    assert_eq!(w.heads(), original.heads());
    let (empty, _) = w.probe(Keep::None, 0.)?;
    assert!(empty.probe(Keep::Flat, 1.).is_err());
    assert!(empty.probe(Keep::Level, 1.).is_err());
    assert!(w.probe(Keep::Whole, f64::NAN).is_err());
    for value in [f64::NAN, f64::INFINITY, -1., 0.] {
        assert!(Press::speed_for(&w, value).is_err())
    }
    Ok(())
}
#[test]
fn sensor_polarity_reverses_with_no_change_of_initial_state() -> Result<()> {
    for c in [-1, 1] {
        let (w, s) = Response::Mild.press().write(2, "lag", [-1, c], 64)?;
        assert_eq!(s.first_slide[B], None);
        assert!(s.first_bound.is_some());
        let other = Response::Strong.on(&w)?;
        assert_eq!(w.heads(), other.heads());
        assert_eq!(w.sections(), other.sections());
        assert!(w.thermal_pair(&other).is_err());
        let (_, mild) = probe(&w)?;
        let (_, strong) = probe(&other)?;
        assert_eq!(mild, c == 1);
        assert_ne!(strong, mild);
    }
    Ok(())
}
#[test]
fn it_matters_that_a_probe_happened_while_waiting() -> Result<()> {
    for reader in RESPONSES {
        let (w, _) = reader.press().write(2, "lag", [-1, -1], 64)?;
        let wait = read(&w, Keep::Whole, 0., 64)?.after;
        let (first, slipped) = probe(&w)?;
        let used = read(&first, Keep::Whole, 0., 32)?.after;
        assert_eq!(probe(&wait)?.1, slipped);
        assert_ne!(probe(&used)?.1, slipped);
        let cross = used.thermal_pair(&wait)?;
        same(cross.total().mechanical, 0.);
        same(
            cross.total().energy(),
            used.total().path_heat.iter().sum::<f64>() + wait.total().contact_heat,
        );
        assert!(probe(&cross)?.1);
    }
    Ok(())
}

#[test]
fn equal_work_uses_the_existing_speed_with_either_sign() -> Result<()> {
    let (w, _) = Response::Mild.press().write(2, "lag", [-1, 1], 64)?;
    // Exercise the dose that exposed a platform-dependent audit residual.
    let dose = work()? * 1.05;
    let delta = Press::speed_for(&w, dose)?;
    assert_eq!(delta.to_bits(), 4613067301296340166);
    for sign in [-1., 1.] {
        let (moving, _) = w.probe(Keep::Whole, sign * 2.75)?;
        let dv = Press::speed_for(&moving, dose)?;
        let (r, cost) = moving.probe(Keep::Whole, dv)?;
        same(cost.impulse, dose);
        assert!(r.heads()[B].v > 0.);
        if sign > 0. {
            assert!(Press::speed_for(&moving, 1e-100).is_err());
        }
    }
    Ok(())
}
