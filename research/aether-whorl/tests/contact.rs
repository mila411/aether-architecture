#![forbid(unsafe_code)]
use aether_whorl::{
    contact::{Motion, Mount, Rotor},
    light::{Line, Past},
    trial::{pass, Trial},
    Pair,
};

#[test]
fn power_and_moment_follow_from_each_moving_endpoint() {
    let m = Mount::new(0.12, 0.25).unwrap();
    for k in -20..21 {
        let x = k as f64 / 4.;
        let w = Motion {
            q: Pair(x.sin(), 0.37 - x / 5.),
            angle: 0.8 * x,
            spin: x,
        };
        let f = Pair(0.7, 1. + x / 3.);
        let c = w.meet(m, f);
        let n = Pair::axis(w.angle);
        let mut torque = 0.;
        let mut spent = 0.;
        for (radius, axis, radial, g) in [
            (w.q.0, n, c.radial.0, c.exit.0),
            (w.q.1, n.turn(), c.radial.1, c.exit.1),
        ] {
            let endpoint = axis * radius;
            let velocity = axis * radial + endpoint.turn() * w.spin;
            let returned = velocity - f;
            let force = f - returned;
            assert!((returned - axis.turn() * g).norm2() < 1e-27);
            assert!((force.dot(axis) - radial).abs() < 1e-13);
            assert!((force.dot(velocity) + returned.norm2() - f.norm2()).abs() < 1e-13);
            torque += endpoint.area(force);
            spent += returned.norm2() + radial * radial;
        }
        assert!((torque - m.lever() * c.witness - c.torque).abs() < 1e-13);
        assert!((2. * f.norm2() - spent - c.torque * w.spin - c.witness.powi(2)).abs() < 1e-13);
        assert!((c.exit.norm2() - c.exit.mix().norm2()).abs() < 1e-13);
        assert!((c.infer_spin(w.q, 0.).unwrap().unwrap() - x).abs() < 1e-13);
    }
}

#[test]
fn signed_light_prepares_only_spin_at_the_join() {
    let p = Trial::FORWARD.run(1024).unwrap().prepared;
    let n = Trial::REVERSE.run(1024).unwrap().prepared;
    for (r, s) in [(p, 5.), (n, -5.)] {
        let m = r.motion();
        assert!(m.q.norm2() < 1e-22 && m.angle.abs() < 1e-10 && (m.spin - s).abs() < 1e-10);
        assert!((r.kinetic() - 0.875).abs() < 1e-10);
        assert!(r.ledger().work.0 < 1. && r.ledger().work.1 < 1.);
        assert!(r.tail().is_err()); // the numerical residual is no licence to radiate
    }
    assert_eq!(p.ledger().incident, n.ledger().incident);
    assert_eq!(p.ledger().work, n.ledger().work);
    assert_eq!(p.ledger().separate, n.ledger().separate);
    assert_eq!(p.ledger().mixed.0, n.ledger().mixed.1);
}

#[test]
fn a_line_alone_will_not_start_this_symmetric_rotor() {
    let p = Trial {
        past: Past::Linear,
        ..Trial::FORWARD
    }
    .run(512)
    .unwrap();
    assert!(p.end.motion().spin.abs() < 1e-10 && p.end.motion().angle.abs() < 1e-10);
    for past in [Past::Curl, Past::ReverseCurl] {
        let a = Trial {
            past,
            ..Trial::FORWARD
        }
        .run(512)
        .unwrap();
        assert!(a.prepared.motion().spin.abs() > 0.3 && a.prepared.motion().angle.abs() > 2.9)
    }
    let a = Trial {
        mount: Mount::LOCKED,
        ..Trial::FORWARD
    }
    .run(512)
    .unwrap();
    assert_eq!(a.end.motion().spin, 0.);
    assert!(a.end.ledger().support.abs() > 0.01);
    assert!(a.peak_angular_error < 1e-10);
}

#[test]
fn labels_and_common_rotation_do_not_enter_the_law() {
    let h = 0.83;
    let a = Trial {
        delay: 0.4,
        ..Trial::FORWARD
    }
    .prepare(512)
    .unwrap();
    let b = a.iter().map(|s| s.rotated(h)).collect::<Vec<_>>();
    for m in [Mount::FREE, Mount::LOCKED, Mount::new(0.09, 0.1).unwrap()] {
        let x = pass(m, 0., &a, |_| {}).unwrap();
        let y = pass(m, h, &b, |_| {}).unwrap();
        assert!((x.end.motion().angle + h - y.end.motion().angle).abs() < 1e-10);
        assert!((x.end.ledger().work - y.end.ledger().work).norm2() < 1e-20);
        assert!((x.end.ledger().mixed - y.end.ledger().mixed).norm2() < 1e-20);
        assert!(y.peak_energy_error < 1e-8 && y.peak_angular_error < 1e-8);
    }
    let f = |t: f64| Pair(0.4, t);
    let full = Line::sample(1., 256, f).unwrap();
    let split = [
        Line::sample(0.75, 192, f).unwrap(),
        Line::sample(0.25, 64, |t| f(t + 0.75)).unwrap(),
    ];
    let run = |lines: &[Line]| pass(Mount::FREE, 0., lines, |_| {}).unwrap().end;
    let u = run(&[full]);
    let v = run(&split);
    assert_eq!(u.motion().angle, v.motion().angle);
    assert_eq!(u.ledger().work, v.ledger().work);
    assert_eq!(u.ledger().mixed, v.ledger().mixed);
}

#[test]
fn bad_light_never_reaches_a_worker() {
    assert!(Mount::new(f64::NAN, 0.).is_err());
    assert!(Mount::new(0.1, -0.1).is_err());
    assert!(Line::sample(1., 0, |_| Pair::ZERO).is_err());
    assert!(Line::sample(1., 256, |_| Pair(f64::INFINITY, 0.)).is_err());
    let mut r = Rotor::rest(Mount::FREE, 0.).unwrap();
    assert!(r.advance(0.01, [Pair(f64::NAN, 0.); 3]).is_err());
    assert_eq!(r.ledger().incident, 0.);
    assert_eq!(r.contact(Pair(0., 1.)).infer_spin(Pair::ZERO, 0.), Ok(None));
    assert_eq!(r.tail().unwrap().stored, 0.);
    assert!(Trial {
        delay: -0.1,
        ..Trial::REVERSE
    }
    .run(128)
    .is_err());
}
