#![forbid(unsafe_code)]
use aether_reed::fold::Slide;

#[test]
fn one_pulse_can_both_pay_and_borrow() {
    for u in [-0.5, 0., 0.25, 0.5] {
        let mut f = Slide::STANDARD.mount(u).unwrap();
        let mut paid = 0.;
        let mut incident = 0.;
        let mut outgoing = 0.;
        let mut returning = false;
        let mut stretched = false;
        let mut far = 0.;
        let dq = 1. / 128.;
        for j in 0..1024 {
            let v: f64 = if j < 64 { 1. } else { 0.125 };
            let q = f64::from(j) * dq;
            let t0 = f.time(q);
            let p = f.scatter(dq, v * v).unwrap();
            let dt = f.time(q + dq) - t0;
            let dr = dq + p.after - p.before;
            assert!(dt > 0. && dr > 0.);
            assert!((p.speed * dt - p.after + p.before).abs() < 1e-13);
            assert!((p.gain * v * dr - v * dq).abs() < 1e-14);
            paid += v * v * dq;
            incident += v * dq;
            outgoing += v * p.gain * dr;
            far += (v * p.gain).powi(2) * dr;
            stretched |= p.gain < 1.;
            returning |= p.gain > 1.;
        }
        assert!(stretched && returning && f.heat() > 0. && f.stored() > 0.);
        assert!((incident - outgoing).abs() < 1e-12);
        assert!((paid - f.heat() - f.stored() - far).abs() < 1e-12);
    }
}

#[test]
fn equilibrium_is_a_delay_even_after_the_redshift_ends() {
    let m = Slide {
        stiffness: 2.,
        drag: 0.5,
        skew: 0.,
    };
    let mut f = m.mount(0.).unwrap();
    for _ in 0..2048 {
        f.scatter(1. / 64., 0.25).unwrap();
    }
    let s = f.scatter(1. / 64., 0.25).unwrap();
    assert!((s.after - 0.125).abs() < 1e-12 && (s.gain - 1.).abs() < 1e-12);
}

#[test]
fn dark_motion_is_exponential_in_medium_time_only() {
    let error = |n: usize| {
        let mut f = Slide::STANDARD.mount(0.25).unwrap();
        for _ in 0..n {
            f.scatter(1. / n as f64, 0.5).unwrap();
        }
        let z = f.extension();
        let t = f.time(1.);
        for _ in 0..n {
            f.scatter(1. / n as f64, 0.).unwrap();
        }
        let tau = f.time(2.) - t;
        assert!(tau < 1. && tau > 0.8);
        (z * (-tau).exp() - f.extension()).abs()
    };
    assert!(error(64) > 3.9 * error(128));
    assert!(error(128) > 3.9 * error(256));
}

#[test]
fn an_overtaking_dark_edge_is_rejected_without_losing_the_past() {
    let mut f = Slide {
        stiffness: 4.,
        drag: 0.125,
        skew: 0.,
    }
    .mount(0.)
    .unwrap();
    for _ in 0..64 {
        f.scatter(1. / 128., 2.).unwrap();
    }
    let before = f;
    for (h, p) in [(1. / 128., 0.), (0., 1.), (1. / 128., f64::NAN)] {
        assert!(f.scatter(h, p).is_err());
        assert_eq!(before, f);
    }
    assert!(Slide::STANDARD.mount(f64::INFINITY).is_err());
}
