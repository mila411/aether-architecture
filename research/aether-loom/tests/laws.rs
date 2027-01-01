#![forbid(unsafe_code)]
use aether_loom::{prepare::Axis, Line, Motion, Relief};
type Ring = Line<16>;
fn close(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() <= t, "{a:e} vs {b:e}");
}
fn compressed(load: f64) -> Ring {
    let mut w = Ring::straight();
    for (i, p) in w.0.iter_mut().enumerate() {
        p.x = if i < 2 { -load } else { load / 7. }
    }
    w
}
#[test]
fn threshold_is_sharp_but_compression_alone_makes_no_choice() {
    let mut cold = compressed(1.);
    close(cold.energy(), Ring::floor(), 1e-14);
    assert_eq!(cold.places(), 0);
    for sign in [-1., 1.] {
        let w = compressed(1. + sign * 1e-7);
        assert_eq!(w.places(), usize::from(sign > 0.));
    }
    cold = compressed(1.25);
    assert_eq!(cold.bend(1).shape().unwrap().side, 0);
    let m = Motion::new(0.25, 64).unwrap();
    for _ in 0..512 {
        m.step(&mut cold);
        assert!(cold.0.iter().all(|v| v.y == 0. && v.b == 0.));
    }
}
#[test]
fn the_two_conditional_wells_and_the_opposite_height_pay_for_themselves() {
    let mut w = compressed(1.6);
    w.0[0].y = 1.08;
    w.0[1].y = -0.84;
    w.0[2].y = -0.24;
    w.0[0].x += 0.08;
    w.0[1].x -= 0.08;
    let f = w.bend(1);
    let s = f.shape().unwrap();
    for z in [s.saddle, s.low, s.high] {
        close(z * z * z + f.a * z + f.b, 0., 2e-14)
    }
    assert_eq!(s.side, 1);
    for k in -20..21 {
        let dz = k as f64 / 7.;
        let mut a = w;
        a.0[0].y += dz;
        a.0[1].y -= dz;
        close(
            a.energy() - w.energy(),
            f.potential(f.z + dz) - f.potential(f.z),
            1e-12,
        )
    }
    let alt = w.partner(1).unwrap();
    assert_eq!(alt.bend(1).shape().unwrap().side, -1);
    close(alt.energy(), w.energy(), 1e-12);
    assert!(alt.partner(1).unwrap().difference(&w) < 1e-12);
}
#[test]
fn closure_dose_and_temperatures() {
    for seed in 0..32 {
        let a = Ring::thermal(seed, 1.);
        for x in a.sums() {
            close(x, 0., 2e-14)
        }
        for axis in [Axis::Across, Axis::Along] {
            let mut x = a;
            let mut y = a;
            x.pulse(axis, 15, 1, 6.);
            y.pulse(axis, 15, -1, 6.);
            close(x.energy() - a.energy(), 6., 1e-12);
            close(x.energy(), y.energy(), 1e-12);
            for s in x.sums() {
                close(s, 0., 2e-14)
            }
        }
    }
    assert!(Motion::new(f64::NAN, 16).is_err());
    assert!(Motion::new(1., 0).is_err());
}
#[test]
fn shifting_the_ring_or_turning_the_light_over_commutes_with_motion() {
    let mut a = Ring::thermal(777, 1.);
    let mut b = a.rotated(5);
    let mut c = a.reflected();
    let m = Motion::new(0.25, 64).unwrap();
    for _ in 0..1280 {
        for s in [&mut a, &mut b, &mut c] {
            m.step(s);
        }
        assert_eq!(a.rotated(5), b);
        assert_eq!(a.reflected(), c);
    }
}
#[test]
fn free_and_observed_paths_have_identical_motion() {
    let mut x = Ring::thermal(7, 1.);
    let mut y = x;
    let mut z = x;
    let m = Motion::new(0.25, 64).unwrap();
    let old = x;
    let mut min = f64::INFINITY;
    for _ in 0..512 {
        let before = y;
        m.step(&mut x);
        let r = m.measure(&mut y, None);
        m.inspect(&mut z, |p, q| min = min.min(p.drift_bound(q)));
        assert_eq!(x, y);
        assert_eq!(x, z);
        assert_eq!(r.labour, 0.);
        for i in 0..16 {
            close(
                y.0[i].kinetic() - before.0[i].kinetic(),
                r.left[i] + r.right[i],
                4e-14,
            );
        }
    }
    close(x.energy(), old.energy(), 1e-7);
    assert!(min.is_finite());
    for s in x.sums() {
        close(s, 0., 2e-12)
    }
    x.reverse();
    for _ in 0..512 {
        m.step(&mut x);
    }
    x.reverse();
    assert!(x.difference(&old) < 2e-10);
}
#[test]
fn control_work_is_visible_at_both_ends_of_the_periodic_line() {
    for i in [0, 1, 15] {
        let mut a = Ring::thermal(111, 1.);
        let e = a.energy();
        let before = a;
        let m = Motion::new(0.25, 64).unwrap();
        let mut bill = 0.;
        for _ in 0..256 {
            let k = a.0.iter().map(|p| p.kinetic()).sum::<f64>();
            let r = m.measure(
                &mut a,
                Some(Relief {
                    at: i,
                    fraction: 1.,
                }),
            );
            let change = a.0.iter().map(|p| p.kinetic()).sum::<f64>() - k;
            close(
                r.labour + r.left.iter().sum::<f64>() + r.right.iter().sum::<f64>(),
                change,
                4e-14,
            );
            bill += r.labour;
        }
        assert!(bill.abs() > 1e-6);
        close(a.energy() - e, bill, 1e-7);
        for (x, y) in a.sums().into_iter().zip(before.sums()) {
            close(x, y, 2e-13)
        }
    }
}
#[test]
fn small_motion_has_no_place_to_write() {
    let m = Motion::new(0.25, 64).unwrap();
    let mut w = Ring::straight();
    w.pulse(Axis::Across, 0, -1, Ring::floor() * 0.999);
    for _ in 0..1024 {
        m.step(&mut w);
        assert_eq!(w.places(), 0);
    }
}

#[test]
fn weak_background_retains_all_four_constraints() {
    let t = 1. / 16_777_216.;
    for seed in 49152..49160 {
        let line = aether_loom::Line::<16>::thermal(seed, t);
        for sum in line.sums() {
            assert!(sum.abs() < 1e-16);
        }
        assert!((t..100. * t).contains(&line.energy()));
        assert_eq!(line.places(), 0);
    }
}
