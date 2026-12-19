use aether_sea::{
    instruments::{local_samples, optical_period, Cone, Dials, Passage, Sensor, Standards},
    measure::Reading,
    Result,
};
use std::f64::consts::TAU;

fn trace(divisions: usize, sign: f64, phase: f64) -> Vec<Reading> {
    (0..=divisions * 2)
        .map(|i| {
            let t = i as f64 / divisions as f64;
            let (s, c) = (phase + sign * TAU * t).sin_cos();
            Reading {
                clock: [0.5 * c, 0.5 * s],
                tilt: t / 3.,
                light: 0.3 * (TAU * t).cos(),
            }
        })
        .collect()
}

#[test]
fn clocks_can_turn_opposite_ways_and_end_after_the_requested_window() -> Result {
    let mut x = Dials {
        a: trace(32, 1., 0.2),
        b: trace(64, -1., -2.),
    };
    let e = x.expose(1e-7, 16, 20)?;
    assert_eq!(e.a, e.b);
    let h = x.observe(Sensor::Orbit, 1e-7, 16, 20)?;
    assert!(h.a.iter().chain(&h.b).all(|&p| p == [5000000, 0]));
    assert!(e.compare(&h).is_err());
    assert!(e.compare(&x.expose(1e-8, 16, 20)?).is_err());
    assert!(e.compare(&x.expose(1e-7, 32, 20)?).is_err());
    x.a[55] = Reading::default();
    x.b[113].light = f64::NAN;
    assert_eq!(e, x.expose(1e-7, 16, 20)?);
    assert!(x.expose(1e-7, 16, 30).is_err());
    assert!(x.expose(1e-7, 16, 0).is_err());
    assert!(x.expose(1e-7, 0, 20).is_err());
    assert!(x.expose(f64::NAN, 16, 20).is_err());
    Ok(())
}

#[test]
fn absence_reversal_and_undersampling_are_not_null_results() {
    let signal = trace(32, 1., 0.);
    let exposure = |a: &[Reading]| local_samples(a, Sensor::Optical, 1e-6, 16, 20);
    assert!(exposure(&[]).is_err());
    assert!(exposure(&signal[..4]).is_err());
    assert!(exposure(&trace(3, 1., 0.)).is_err());
    for item in [
        signal[1],
        signal[2],
        Reading {
            tilt: f64::NAN,
            ..signal[3]
        },
        Reading {
            light: 9.,
            ..signal[3]
        },
        Reading {
            clock: [0., 0.],
            ..signal[3]
        },
    ] {
        let mut x = signal.clone();
        x[3] = item;
        assert!(exposure(&x).is_err());
    }
    assert!(Dials::default().expose(1e-8, 32, 44).is_err());
}

#[test]
fn winding_reader_uses_resolved_local_periods_and_no_external_time() -> Result {
    for (d, s, p) in [(17, 1., 0.), (44, -1., 2.7), (53, 1., -3.)] {
        let r = trace(d, s, p);
        assert!((optical_period(&r, 0.025)? - 1.).abs() < 1e-13);
        assert!(optical_period(&r, 0.31).is_err());
        assert!(optical_period(&r[..d], 0.025).is_err());
        assert!(optical_period(&r, f64::NAN).is_err());
    }
    Ok(())
}

#[test]
fn a_fit_to_arms_also_hides_an_unseen_angle_but_not_a_winding() -> Result {
    let raw = Standards::default();
    let still = Cone {
        speed: 2.,
        wind: [0.; 2],
    };
    let reference = still.pass([1., 0.], raw)?;
    for u in [-1.5, -0.5, 0.4, 1.1] {
        let moving = Cone {
            wind: [u, 0.],
            ..still
        };
        let [x, y, _] = moving.dial(raw)?;
        let fitted = Standards::fit(reference, x, y)?;
        let ratio = (1. - (u / still.speed).powi(2)).sqrt();
        assert!((fitted.rate - ratio).abs() < 2e-15);
        assert!((fitted.axial - ratio).abs() < 2e-15);
        assert!((fitted.synchrony - u / still.speed.powi(2)).abs() < 2e-15);
        for point in [[3., 4.], [-0.2, 2.1], [0., 1.], [1., 0.]] {
            let a = still.pass(point, raw)?;
            let b = moving.pass(point, fitted)?;
            assert!((a.out - b.out).abs() < 1e-13 && (a.back - b.back).abs() < 1e-13);
        }
        let winding = moving.pass(
            [1., 0.],
            Standards {
                synchrony: 0.,
                ..fitted
            },
        )?;
        assert!(((winding.back - winding.out) / winding.total() - u / still.speed).abs() < 1e-14);
        let detuned = Cone {
            speed: 1.8,
            ..moving
        }
        .pass([1., 0.], fitted)?;
        assert!((detuned.back - detuned.out).abs() > 1e-3);
    }
    assert!(Standards::fit(reference, Passage { out: 0., back: 0. }, reference).is_err());
    assert!(Cone {
        wind: [2., 0.],
        ..still
    }
    .dial(raw)
    .is_err());
    assert!(still.pass([0., 0.], raw).is_err());
    Ok(())
}
