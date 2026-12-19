//! No handles, no successor table, and no optical record are restored.
use aether_sea::{
    continuity::{Drive, Law, Light, Motion, Response},
    Result,
};
use std::f64::consts::{PI, TAU};

fn close(x: f64, y: f64, tol: f64) {
    assert!(
        (x - y).abs() <= tol,
        "{x} and {y} differ by more than {tol}"
    );
}

#[test]
fn only_the_spectrum_survives_a_division() -> Result {
    let law = Law::default();
    let mut x = Motion::ripple(40, law, 0.01, 0.)?;
    let mut y = x.clone();
    assert!(x.islands(2.5, 256)?.is_empty());
    for k in 1..=1300 {
        x.step(0.005, Drive::default())?;
        y.step(0.005, Drive::default())?;
        if k % 20 == 0 {
            y = Motion::from_moments(law, &y.moments(), None)?;
            assert_eq!(x, y);
            assert_eq!(y.strain(), None);
        }
        match k {
            1000 => {
                let arcs = x.islands(2.5, 256)?;
                assert_eq!(arcs.len(), 1);
                assert_eq!(arcs[0].peaks().len(), 1);
            }
            1070 => {
                let arcs = x.islands(2.5, 256)?;
                assert_eq!(arcs.len(), 1);
                assert_eq!(arcs[0].peaks().len(), 2);
                assert!(arcs[0].crest().is_none());
                assert!(x.light(&arcs[0], 0.32).is_err());
                assert!(x.islands(2.7, 256)?.is_empty());
                // A bright unresolved field still radiates.
                assert!(x.ambient(2.5, 0.32, 256, 128)?.contrast().is_some());
            }
            1300 => {
                let arcs = x.islands(2.5, 256)?;
                assert_eq!(arcs.len(), 2);
                assert!(arcs.iter().all(|a| a.crest().is_some()));
            }
            _ => {}
        }
    }
    Ok(())
}

#[test]
fn flat_means_flat_and_a_zero_fundamental_can_be_invariant() -> Result {
    let mut flat = Motion::ripple(24, Law::default(), 0., 0.)?;
    let mut z = flat.moments();
    z[2] = [0.02, 0.];
    z[3] = [0., 0.03];
    let mut free = Motion::from_moments(Law::default(), &z, None)?;
    let mut fixed = Motion::from_moments(
        Law {
            second: -6.,
            response: Response::Constant,
            ..Law::default()
        },
        &z,
        None,
    )?;
    for _ in 0..100 {
        for x in [&mut flat, &mut free, &mut fixed] {
            x.step(0.005, Drive::default())?;
        }
    }
    assert_eq!(flat.intensity(2.1), 1.);
    assert!(flat.ambient(2.7, 0.32, 256, 32)?.contrast().is_none());
    assert_eq!(free.coherence(), 0.);
    assert!(fixed.coherence() > 1e-5);
    Ok(())
}

#[test]
fn diffusion_and_common_rotation_match_the_linear_solution() -> Result {
    let law = Law {
        diffusion: 0.125,
        first: 0.,
        second: 0.,
        spin: -1.7,
        ..Law::default()
    };
    let mut x = Motion::ripple(16, law, 0.15, 2.4)?;
    for _ in 0..250 {
        x.step(0.004, Drive::default())?;
    }
    for theta in [-2., 0., 2.35, 7.] {
        close(
            x.intensity(theta),
            1. + 0.30 * (-0.125_f64).exp() * (theta - 0.7).cos(),
            1e-12,
        );
    }
    Ok(())
}

#[test]
fn passage_cannot_change_a_future_and_integrals_close_across_the_seam() -> Result {
    let law = Law {
        spin: 0.,
        ..Law::delayed()
    };
    let mut x = Motion::ripple(40, law, 0.01, 0.)?;
    for _ in 0..1750 {
        x.step(0.005, Drive::default())?;
    }
    let mut plain = x.clone();
    let arc = x.islands(2.7, 181)?.pop().unwrap();
    let center = arc.crest().unwrap();
    close(center, TAU, 1e-11);
    let left = arc.midpoint() - arc.width() / 2.;
    let right = left + arc.width();
    close(x.intensity(left), 2.7, 1e-11);
    close(x.intensity(right), 2.7, 1e-11);
    close(
        x.cumulative(right) - x.cumulative(left),
        x.inside(&arc),
        1e-13,
    );
    close(x.cumulative(left + TAU) - x.cumulative(left), 1., 1e-13);
    let mut marked = x.restrict(&arc)?;
    let mut all = x.whole();
    let start = marked.total();
    close(start, 0.80546779438, 1e-8);
    for _ in 0..650 {
        let flow = x.step(0.005, Drive::default())?;
        all.follow(flow)?;
        marked.follow(flow)?;
        plain.step(0.005, Drive::default())?;
    }
    assert_eq!(x, plain);
    assert_eq!(marked.total(), start);
    assert_eq!(all.total(), 1.);
    let arcs = x.islands(2.7, 256)?;
    assert_eq!(arcs.len(), 2);
    for a in &arcs {
        assert_eq!(all.inside(a), x.inside(a));
        close(marked.inside(a), 0.232220087255, 1e-7);
        assert!(marked.inside(a) < x.inside(a));
    }
    close(marked.inside(&arcs[0]), marked.inside(&arcs[1]), 1e-12);
    Ok(())
}

#[test]
fn a_mirror_exchanges_the_wings_even_with_an_unrelated_spin() -> Result {
    let mut x = Motion::ripple(32, Law::default(), 0.01, -1.4)?;
    let mut y = Motion::ripple(
        32,
        Law {
            spin: -2.2,
            ..Law::default()
        },
        0.01,
        0.71,
    )?;
    for i in 0..1300 {
        let twist = match i {
            980..990 => 2.,
            1000..1010 => -2.,
            _ => 0.,
        };
        x.step(0.005, Drive { focus: 0., twist })?;
        y.step(
            0.005,
            Drive {
                focus: 0.,
                twist: -twist,
            },
        )?;
    }
    let read = |f: &Motion| -> Result<Vec<f64>> {
        let mut a = f
            .islands(2.5, 200)?
            .iter()
            .map(|i| f.light(i, 0.32)?.contrast())
            .collect::<Result<Vec<_>>>()?;
        a.sort_by(f64::total_cmp);
        Ok(a)
    };
    let a = read(&x)?;
    let b = read(&y)?;
    assert_eq!((a.len(), b.len()), (2, 2));
    close(a[0], -b[1], 1e-11);
    close(a[1], -b[0], 1e-11);
    assert!(a[0] < 0. && a[1] > 0. && a[0] + a[1] < -2e-5);
    let both = |f: &Motion| f.ambient(2.5, 0.32, 200, 128).unwrap().contrast().unwrap();
    close(both(&x), -both(&y), 1e-11);
    Ok(())
}

#[test]
fn a_primitive_of_the_flux_has_the_declared_velocity() -> Result {
    let law = Law::delayed();
    let mut x = Motion::ripple(32, law, 0.01, 2.)?;
    for _ in 0..1250 {
        x.step(0.005, Drive::default())?;
    }
    let mut y = x.clone();
    let h = 1e-6;
    y.step(h, Drive::default())?;
    let z = x.moments();
    for theta in [0.3, 1.8, 2.5, 5.] {
        let slope = (x.intensity(theta + h) - x.intensity(theta - h)) / (2. * h);
        let moment =
            |k: usize| z[k][1] * (k as f64 * theta).cos() - z[k][0] * (k as f64 * theta).sin();
        let v =
            law.spin + law.first * moment(1) + law.second * x.strain().unwrap().powi(2) * moment(2);
        let j = v * x.intensity(theta) - law.diffusion * slope;
        close(
            TAU * (y.cumulative(theta) - x.cumulative(theta)) / h,
            law.spin - j,
            5e-5,
        );
    }
    Ok(())
}

#[test]
fn invalid_input_does_not_advance_the_medium() -> Result {
    let law = Law::default();
    for n in [0, 1, 65, usize::MAX] {
        assert!(Motion::ripple(n, law, 0., 0.).is_err());
    }
    let mut x = Motion::ripple(32, law, 0.2, 0.)?;
    let original = x.clone();
    assert!(Motion::from_moments(law, &x.moments(), Some(0.)).is_err());
    assert!(Motion::from_moments(Law::delayed(), &x.moments(), None).is_err());
    assert!(Motion::from_moments(law, &[], None).is_err());
    let mut z = x.moments();
    z[1][0] = 0.9;
    assert!(Motion::from_moments(law, &z, None).is_err());
    for dt in [f64::NAN, -0.005, 0., 0.5] {
        assert!(x.step(dt, Drive::default()).is_err());
    }
    for twist in [f64::INFINITY, f64::NAN, 1000.] {
        assert!(x.step(0.005, Drive { focus: 0., twist }).is_err());
    }
    assert_eq!(original, x);
    assert!(x.islands(1., 200).is_err());
    assert!(x.islands(1.1, 16).is_err());
    let arc = x.islands(1.1, 256)?.pop().unwrap();
    assert!(x.radiance(&arc, 1.1, 0.2, 3).is_err());
    assert!(x.light(&arc, PI).is_err());
    assert!(x.ambient(3., 0.2, 256, 1).is_err());
    assert!(x.ambient(3., f64::NAN, 256, 32).is_err());
    let flow = x.step(0.005, Drive::default())?;
    let other = Motion::ripple(24, law, 0., 0.)?;
    assert!(other.whole().follow(flow).is_err());
    assert!(Light {
        early: 0.,
        crest: 1.,
        late: 0.
    }
    .contrast()
    .is_err());
    Ok(())
}

#[test]
fn the_central_valley_and_balanced_flux_need_no_optical_gate() -> Result {
    let law = Law {
        spin: 0.,
        ..Law::default()
    };
    let mut x = Motion::ripple(48, law, 0.01, 0.)?;
    let mut one = Motion::ripple(48, Law { second: 0., ..law }, 0.01, 0.)?;
    for i in 1..=4000 {
        x.step(0.005, Drive::default())?;
        one.step(0.005, Drive::default())?;
        match i {
            1050 => assert!(x.gradient(0.01) < 0. && x.intensity(0.) > x.intensity(0.01)),
            1060 => assert!(x.gradient(0.01) > 0. && x.intensity(0.) < x.intensity(0.01)),
            _ => {}
        }
    }
    let z = x.moments();
    let a = law.first * z[1][0];
    let b = law.second * z[1][0].powi(4) * z[2][0];
    let peak = (-a / (2. * b)).acos();
    close(peak, 0.7699036, 1e-6);
    for side in [-peak, peak] {
        close(x.gradient(side), 0., 1e-9);
        assert!(x.intensity(side) > x.intensity(0.) + 2.);
        assert!(one.intensity(side) < one.intensity(0.));
    }
    // A large advective current and an opposing diffusive one.
    let mut high = 0_f64;
    for i in 0..256 {
        let p = TAU * i as f64 / 256.;
        let drift = -x.intensity(p) * (a * p.sin() + b * (2. * p).sin());
        high = high.max(drift.abs());
        close(drift, law.diffusion * x.gradient(p), 1e-9);
        close(
            x.gradient(p),
            (x.intensity(p + 1e-5) - x.intensity(p - 1e-5)) / 2e-5,
            5e-8,
        );
    }
    assert!(high > 0.8);
    Ok(())
}
