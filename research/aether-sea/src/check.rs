//! Independent numerical checks of the constrained equation.
use super::*;
use motion::{impulse, Region};

fn oriented(i: usize, j: usize) -> Turn {
    let mut n = [0.1 + i as f64 * 0.05, 0.3, -0.2, 0.09 * j as f64, 0.8];
    let len = dot(n, n).sqrt();
    n = n.map(|v| v / len);
    Turn { n, p: [0.; 5] }
}

#[test]
fn force_is_the_tangent_gradient_of_the_recorded_energy() -> Result {
    let law = prepare::luminous().conservative();
    let h = 0.6;
    let rest = Sea::new([5, 4], h, law, oriented)?;
    let mut kicked = rest.clone();
    let heat = impulse(&mut kicked.cells, 5, h, law, 1., Region::Whole);
    assert_eq!(heat, 0.);
    // Include a corner. Each of its four bonds must occur exactly once,
    // including the two periodic ones.
    for i in [0, 7, 19] {
        for j in 0..5 {
            let varied = |eps| {
                let mut w = rest.clone();
                w.cells[i].p[j] = 1.;
                w.cells[i].project();
                w.cells[i].drift(eps);
                w.cells[i].p = [0.; 5];
                w.budget().energy
            };
            let delta = 1e-5;
            let slope = (varied(delta) - varied(-delta)) / (2. * delta * h * h);
            assert!(
                (kicked.cells[i].p[j] + slope).abs() < 2e-8,
                "point {i} direction {j}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_free_arc_and_its_projected_integrator_agree() {
    let mut p = oriented(3, 2);
    p.p = [0.13, -0.32, 0.1, 0.6, -0.2];
    p.project();
    let original = p;
    let kinetic = dot(p.p, p.p);
    p.drift(2.35);
    assert!((dot(p.p, p.p) - kinetic).abs() < 2e-15);
    p.drift(-2.35);
    assert!(error(&p, &original) < 2e-15);
    // Independent algorithms for the same spatially homogeneous ODE.
    let k = prepare::luminous();
    let mut site = original;
    let released = site.flight(k, 0.08);
    let mut full = Sea::new([3, 3], 1., k, |_, _| original).unwrap();
    let reference = full.advance(256, 0.08 / 256.).unwrap() / 9.;
    assert!(error(&site, &full.cells[0]) < 5e-6);
    assert!(released >= 0. && (released - reference).abs() < 1e-6);
}

fn error(a: &Turn, b: &Turn) -> f64 {
    a.n.iter()
        .chain(&a.p)
        .zip(b.n.iter().chain(&b.p))
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

#[test]
fn conservative_dynamics_reverse_and_spin_has_no_numerical_source() -> Result {
    let mut w = prepare::cloud(17, Law::default().conservative(), 0.2, 0.85)?;
    let start = w.clone();
    for _ in 0..2 {
        assert_eq!(w.advance(40, 0.1)?, 0.);
        assert!((w.budget().spin.abs() - start.budget().spin).abs() < 1e-11);
        for c in &mut w.cells {
            c.p = c.p.map(|v| -v);
        }
    }
    for (a, b) in w.samples().iter().zip(start.samples()) {
        assert!(error(a, b) < 5e-12);
    }
    Ok(())
}

#[test]
fn spin_loss_and_energy_balance_are_independent_checks() -> Result {
    let law = Law::default();
    let initial = prepare::cloud(17, law, 0.2, 0.85)?;
    let start = initial.budget();
    let mut previous = f64::INFINITY;
    for steps in [20, 40, 80] {
        let mut w = initial.clone();
        let exported = w.advance(steps, 2. / steps as f64)?;
        let b = w.budget();
        let residual = (b.energy + exported - start.energy).abs();
        assert!(exported > 0.);
        assert!((b.spin - start.spin * (-law.drag * 2.).exp()).abs() < 5e-11);
        assert!(residual < 0.33 * previous, "{residual} vs {previous}");
        previous = residual;
    }
    Ok(())
}

#[test]
fn an_impulse_cannot_skip_untouched_bonds() -> Result {
    let mut w = Sea::new([11, 9], 1., Law::default(), |i, j| {
        let mut c = Turn::default();
        if (i, j) == (0, 0) {
            c.p[3] = 0.2;
        }
        c
    })?;
    w.step(0.1)?;
    for (i, j) in [(0, 1), (1, 0), (10, 0), (0, 8)] {
        assert!(w.at(i, j).unwrap().n[3] > 0.);
    }
    for (i, j) in [(0, 2), (1, 1), (9, 0), (0, 7)] {
        assert_eq!(*w.at(i, j).unwrap(), Turn::default());
    }
    Ok(())
}

#[test]
fn a_fixed_control_has_no_roundoff_interval_and_a_tiny_stream_cannot_stall() -> Result {
    let w = Sea::new([6, 7], 0.5, Law::default(), |_, _| Turn::default())?;
    let mut plan = tide::Plan::new(2, 1., 0.1);
    plan.variable = false;
    let d = tide::reference(&w, plan)?;
    for log in d.logs {
        assert_eq!(log.bulk, 10);
        assert_eq!(log.faces, 20);
        assert!(log.short > 0.099);
    }
    let tiny = f64::from_bits(1);
    assert!(tide::reference(&w, tide::Plan::new(2, tiny, tiny)).is_err());
    Ok(())
}
