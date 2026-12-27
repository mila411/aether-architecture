#![forbid(unsafe_code)]
use aether_yoke::joint::{power, Bearing, Ends};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, FRAC_PI_8};

const FREE: Bearing = Bearing::Free {
    inertia: 0.08,
    drag: 0.12,
};

#[test]
fn signed_partial_split_and_transparent_limit() {
    let [x, y] = [[0.75, -0.25, 0.2], [-0.5, 0.6, 0.1]];
    for (angle, c, s) in [
        (0., 1., 0.),
        (FRAC_PI_8, FRAC_1_SQRT_2, FRAC_1_SQRT_2),
        (FRAC_PI_4, 0., 1.),
    ] {
        let mut joint = Bearing::Locked(angle).start().unwrap();
        let r = joint.scatter([x, y], 0.05).unwrap();
        for k in 0..3 {
            assert!((r.out[0][k] - c * x[k] - s * y[k]).abs() < 1e-15);
            assert!((r.out[1][k] - s * x[k] + c * y[k]).abs() < 1e-15);
        }
        assert!(r.work.iter().all(|a| a.abs() < 1e-15));
        assert_eq!(joint.kinetic(), 0.);
    }
}

#[test]
fn symmetric_and_antisymmetric_incidence_do_not_turn_a_fresh_joint() {
    for sign in [-1., 1.] {
        let mut joint = FREE.start().unwrap();
        for _ in 0..64 {
            let a = [0.8, 0.1, -0.5];
            let r = joint.scatter([a, a.map(|x| x * sign)], 1. / 64.).unwrap();
            assert!(r.residual.abs() < 1e-14);
        }
        assert!((joint.angle() - FRAC_PI_4).abs() < 2e-14);
        assert!(joint.kinetic() + joint.heat() < 1e-26);
    }
}

#[test]
fn reflection_interchanges_the_whole_instrument_including_the_dark_tail() {
    let mut l = FREE.start().unwrap();
    let mut r = l;
    let mut tail = 0.;
    let mut balance = 0.;
    let h = 1. / 512.;
    for i in 0..1536 {
        let a: Ends = match i {
            0..=127 => [[1., 0., 0.], [0.; 3]],
            128..=255 => [[1., -0.5, 0.], [0., 0.4, 0.]],
            256..=383 => [[0., 0., 0.], [0., 0.4, 1.]],
            _ => [[0.; 3]; 2],
        };
        let f = l.scatter(a, h).unwrap();
        let g = r.scatter([a[1], a[0]], h).unwrap();
        for k in 0..3 {
            assert!((f.out[0][k] - g.out[1][k]).abs() < 3e-13);
            assert!((f.out[1][k] - g.out[0][k]).abs() < 3e-13);
        }
        assert!((l.angle() + r.angle() - FRAC_PI_2).abs() < 2e-13);
        assert!((l.speed() + r.speed()).abs() < 3e-13);
        assert!(f.chord_error < 2e-15 && f.residual.abs() < 2e-14);
        let output = power(f.out[0]) + power(f.out[1]);
        balance += h * (power(a[0]) + power(a[1]) - output);
        if i >= 384 {
            tail += h * output;
        }
    }
    assert!((balance - l.heat() - l.kinetic()).abs() < 1e-13);
    assert!(tail > 1e-5);
}

#[test]
fn bad_input_and_unresolved_rotation_are_atomic() {
    for a in [
        Bearing::Free {
            inertia: 0.,
            drag: 1.,
        },
        Bearing::Free {
            inertia: 1.,
            drag: -1.,
        },
        Bearing::Locked(f64::NAN),
    ] {
        assert!(a.start().is_err());
    }
    let a = Bearing::Free {
        inertia: 1e-6,
        drag: 0.,
    }
    .start()
    .unwrap();
    let mut b = a;
    assert!(b.scatter([[f64::NAN; 3]; 2], 0.01).is_err());
    assert!(b.scatter([[1., 0., 0.], [0.; 3]], 0.125).is_err());
    assert_eq!(b, a);
}
