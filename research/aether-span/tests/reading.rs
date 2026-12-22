#![forbid(unsafe_code)]
use aether_span::readout::*;
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

fn present(r: Reading) -> Shape {
    if let Reading::Present(v) = r {
        v
    } else {
        panic!("expected a measurable span, got {r:?}")
    }
}

#[test]
fn two_instantaneous_lengths_from_an_analytic_breather() {
    for eta in [0.76_f64, 0.85, 0.94] {
        let omega = (1. - eta * eta).sqrt();
        for phase in [0.1_f64, 0.95, 1.42, 2.18, -1.2] {
            let height = eta / omega * phase.sin();
            for x in [-2.5_f64, -0.6, 0., 0.4, 1.8] {
                let u = height / (eta * x).cosh();
                let q = 4. * u.atan();
                let p = 4. * eta * phase.cos() / ((eta * x).cosh() * (1. + u * u));
                let spatial = -4. * eta * u * (eta * x).tanh() / (1. + u * u);
                let m = infer([
                    q.abs(),
                    p.abs() * FRAC_1_SQRT_2,
                    spatial.abs() * FRAC_1_SQRT_2,
                ]);
                if height.abs() < 1. {
                    assert_eq!(m, Reading::Absent);
                } else {
                    let s = present(m);
                    assert!((s.distance - x.abs()).abs() < 1e-11);
                    assert!((s.width - 2. * height.abs().acosh() / eta).abs() < 1e-11);
                }
            }
        }
    }
}

#[test]
fn do_not_assign_an_absent_body_to_a_dead_or_invalid_tap() {
    for x in [
        [0., 0., 0.],
        [TAU, 0., 0.],
        [1., -0.5, 0.],
        [PI, 2., 0.],
        [1., 1., 100.],
        [1., 0., f64::NAN],
    ] {
        assert_eq!(infer(x), Reading::Unresolved)
    }
    assert_eq!(infer([0.4, 0., 0.]), Reading::Absent);
    assert!(Mark::encode([0., 0., 16.]).is_none());
    assert!(Mark::encode([f64::NAN, 0., 0.]).is_none());
    let m = Mark([0, 34, 65535]);
    assert_eq!(Mark::encode(m.values()), Some(m));
    assert_eq!(m.diameter(), None);
}
#[test]
fn a_scale_free_decision_has_a_dead_band_in_both_directions() {
    assert_eq!(change(0., 0.), Change::Level);
    assert_eq!(change(0., 0.01), Change::Larger);
    assert_eq!(change(1.1, 1.), Change::Level);
    assert_eq!(change(1., 1.1), Change::Level);
    assert_eq!(change(1.10001, 1.), Change::Smaller);
    let sample = Input {
        trace: Some(Mark([8481, 672, 4261])),
        now: Some(Mark([4563, 516, 2756])),
    };
    assert_eq!(sample.reply(), "+=");
    let d = sample.now.unwrap().diameter().unwrap();
    let r = present(sample.now.unwrap().read());
    assert_eq!(d.distance, 2. * r.distance);
    assert_eq!(d.width, r.width);
    assert_eq!(
        sample.trace.unwrap().diameter().unwrap().changes(d),
        sample.decision().unwrap()
    );
    assert_eq!(
        Input {
            trace: None,
            ..sample
        }
        .reply(),
        "??"
    );
}
