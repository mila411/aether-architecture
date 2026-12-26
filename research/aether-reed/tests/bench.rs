#![forbid(unsafe_code)]
use aether_reed::{
    contact::{Return, Rule},
    Bench, Mount,
};
use aether_shuttle::shuttle::{race, FEE, STROKE};

#[test]
fn clamping_recovers_the_fixed_shaft_and_spring_experiment() {
    for (u, fee) in [(0., FEE), (0.25, 0.027487), (-0.25, 3. / 128.)] {
        let mut b = Bench {
            mount: Mount::Clamped,
            n: 128,
            drift: u,
            ..Bench::default()
        };
        b.meter.fee = fee;
        let r = b.run().unwrap();
        let old = race(u, STROKE, fee, 3, b.n).unwrap();
        assert_eq!(r.origins, old.run.rig.origins);
        assert_eq!(r.post.peak_extension, 0.);
        let f = old.run.end;
        for (i, z) in [f.left, f.right].iter().enumerate() {
            let p = r.catches[i];
            let a = z.shaft;
            assert!((p.kept - a.work).abs() < 1e-12);
            assert!((p.caught - a.catch).abs() < 1e-12);
            assert!((p.own.unwrap() - a.first.unwrap()).abs() < 1e-10);
            assert!((p.closed.unwrap() - a.receipt.unwrap()).abs() < 1e-10);
            assert_eq!(p.closed, p.remote);
            assert!((p.energy.unwrap() - p.remote.unwrap()).abs() < 1e-10);
            let actual = r.log[i].last().unwrap().returned;
            let s = old.returns[1 - i];
            assert!((s.delivered - actual).abs() < 1e-12);
            assert_eq!(p.paid.is_some(), s.arrival.is_some());
            if let Some(t) = s.arrival {
                assert!((p.paid.unwrap() - t).abs() < 2. / (b.n * b.n) as f64);
            }
        }
    }
}

#[test]
fn move_only_the_post_then_move_the_trigger() {
    let run = |mount| {
        Bench {
            mount,
            n: 128,
            ..Bench::default()
        }
        .run()
        .unwrap()
    };
    let fixed = run(Mount::Clamped);
    let post = run(Mount::Pinned);
    let split = run(Mount::Split);
    let shared = run(Mount::Shared);
    assert_eq!(fixed.origins, post.origins);
    assert_eq!(split.origins, shared.origins);
    assert!(fixed.lag().unwrap() > 0.09 && split.lag().unwrap() < -0.09);
    assert!((post.lag().unwrap() - fixed.lag().unwrap()).abs() < 1e-11);
    assert!((split.lag().unwrap() - shared.lag().unwrap()).abs() < 1e-11);
    assert!(shared.pitch(0, 3).unwrap() - split.pitch(0, 3).unwrap() > 0.01);
    assert!(split.catches[1].energy.unwrap() - split.catches[1].remote.unwrap() > 1.9);
    for r in [&fixed, &post, &split, &shared] {
        assert!(r.residual() < 1e-10);
        assert!(r.post.ledger.before > 0. && r.post.ledger.after > 0.);
        for i in 0..2 {
            let c = r.post.crossing[i].unwrap();
            assert!((c.there - r.catches[1 - i].remote.unwrap()).abs() < 1e-10);
            assert!(r.catches[i].own.unwrap() < c.fold && c.fold < c.there);
        }
    }
}

#[test]
fn orientation_of_updates_cannot_move_a_front() {
    let mut b = Bench::soft(0.0095, Rule::Energy, Return::Shaft(1.));
    b.n = 128;
    b.extra = true;
    b.meter.reflect = 0.5;
    let a = b.run().unwrap();
    b.reverse = true;
    let d = b.run().unwrap();
    assert_eq!(a.probe, a.pitch(0, 3));
    assert_eq!(a.origins, d.origins);
    assert_eq!(a.catches, d.catches);
    assert_eq!(a.log, d.log);
    assert_eq!(a.post.ledger, d.post.ledger);
    for i in 0..2 {
        let c = a.post.crossing[i].unwrap();
        assert!((c.back - a.catches[i].echo.unwrap()).abs() < 1e-10);
    }
}

#[test]
fn silent_or_inconsistent_inputs_do_not_get_a_free_report() {
    let mut b = Bench {
        n: 64,
        ..Bench::default()
    };
    b.meter.fee = 0.;
    let a = b.run().unwrap();
    for p in a.catches {
        assert!(p.own.is_some() && p.closed.is_none() && p.paid.is_none() && p.sent == 0.);
    }
    b.drift = 0.117;
    assert!(b.run().is_err());
    b.drift = 0.;
    b.post.drag = 2.;
    assert!(b.run().is_err());
    b.clock.drag = 2.;
    b.meter.outlet = Return::Shaft(1.01);
    assert!(b.run().is_err());
}
