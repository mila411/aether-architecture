#![forbid(unsafe_code)]
use aether_yoke::{
    cases::{named, CASES},
    COST, STROKE,
};

#[test]
fn a_transparent_lock_recovers_the_original_device() {
    for (key, control) in [
        ("reed", "loop"),
        ("reed-empty", "empty"),
        ("reed-travel", "quiet"),
        ("reed-half-percent", "enough"),
    ] {
        let y = named(key, 128).unwrap().run().unwrap();
        let r = aether_reed::devices::named(control, 128)
            .unwrap()
            .run()
            .unwrap();
        for i in 0..2 {
            let h = y.hands[i];
            let p = r.catches[i];
            for (x, z) in [
                (h.stroke, p.own),
                (h.energy, p.energy),
                (h.displacement, p.remote),
                (h.closure, p.closed),
            ] {
                assert!((x.unwrap_or(-1.) - z.unwrap_or(-1.)).abs() < 1e-8);
            }
            for (a, b) in y.log[i].iter().zip(&r.log[i]) {
                for (x, z) in [
                    (a.dial, b.dials.here),
                    (a.mass, b.mass),
                    (a.shaft, b.kept),
                    (a.reply, b.returned),
                    (a.dose, b.other.energy),
                    (a.travel[0], b.other.travel),
                ] {
                    assert!((x - z).abs() < 2e-10);
                }
            }
        }
        let a = y.account;
        let p = r.post.ledger;
        assert!((a.downstream + a.in_spur - p.after).abs() < 1e-10);
        assert!((a.upstream - p.before).abs() < 1e-10);
    }
}

#[test]
fn each_cut_includes_the_spur_and_ignores_visit_order() {
    for &key in CASES {
        let mut b = named(key, 128).unwrap();
        let r = b.run().unwrap();
        b.reverse = true;
        let rev = b.run().unwrap();
        assert_eq!(r.account, rev.account);
        assert_eq!(r.log, rev.log);
        assert_eq!(r.hands, rev.hands);
        assert_eq!(r.at_stroke, rev.at_stroke);
        let a = r.account;
        assert!(a.upstream > 0. && a.downstream > 0.);
        assert_eq!(a.in_spur > 0., b.slide.is_some());
        assert!(a.error.abs() < 1e-10 && a.peak_work < 1e-12 && a.peak_chord < 1e-12);
        assert!((a.spin + a.brake - a.joint_work.iter().sum::<f64>()).abs() < 1e-11);
        assert!(r.film.last().is_some_and(|x| (x.at - 16.).abs() < 1e-10));
    }
}

#[test]
fn one_witness_precedes_follows_and_survives_a_missing_stroke() {
    let runs = ["empty", "one-percent", "full"].map(|key| named(key, 256).unwrap().run().unwrap());
    let wait = runs[0].hands[1].first_return.unwrap();
    assert!(wait > 9.98 && wait < 10.);
    assert_eq!(runs[0].verdict(0, 1e-5), Some(false));
    assert_eq!(runs[0].hands[0].caught, 0.);
    assert!(runs[0].hands[1].local.reply > 0.06);
    let late = runs[1].hands[0].stroke.unwrap();
    assert!(runs[2].hands[0].stroke.unwrap() < wait && wait < late);
    for r in &runs {
        assert_eq!(r.hands[1].first_return, Some(wait));
        assert_eq!(r.log[1][..2700], runs[0].log[1][..2700]);
        assert!(r.hands[1].position_at_closure.unwrap() < COST);
    }
    let p = runs[1].at_stroke[0].unwrap();
    assert_eq!(p.incident[0], 0.);
    assert!(p.spring_work() > 0.015 && p.report_work < -0.014);
    assert!(p.spin() > 0. && p.brake > 0.);
    assert_eq!(runs[1].verdict(0, 1e-5), Some(true));
}

#[test]
fn release_is_necessary_and_displacement_can_also_be_wrong() {
    let get = |name| named(name, 128).unwrap().run().unwrap();
    let held = get("held");
    assert_eq!(held.hands[0].stroke, None);
    assert!(held.hands[1].held > 0.16);
    assert_eq!(held.hands[1].local.reply, 0.);
    assert_eq!(get("self").verdict(0, 1e-5), Some(false));
    let stale = get("travel-empty");
    assert_eq!(stale.verdict(0, 1e-5), Some(false));
    assert!(stale.hands[1].closure.unwrap() < 9.);
    assert_eq!(get("reed-travel").hands[1].closure, None);
    let under = get("half-percent");
    assert!(under.hands[0].local.shaft < STROKE);
    assert_eq!(under.verdict(0, 1e-5), None);
    assert_eq!(get("reed-half-percent").verdict(0, 1e-5), Some(true));
}

#[test]
fn invalid_drives_fail_closed() {
    assert!(named("empty", 33).unwrap().run().is_err());
    assert!(named("unknown", 128).is_err());
    let mut b = named("loop", 128).unwrap();
    b.feed[0] = f64::NAN;
    assert!(b.run().is_err());
    b.feed = [1.; 2];
    b.fee = 0.;
    assert!(b.run().is_err());
}

#[test]
fn reflect_the_clock_masses_legs_source_and_shutters() {
    for key in [
        "one-percent",
        "empty",
        "held",
        "loop",
        "travel",
        "fixed-flight",
    ] {
        let rig = named(key, 256).unwrap();
        let a = rig.run().unwrap();
        let b = rig.mirrored().run().unwrap();
        let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-9, "{key}  {x} / {y}");
        for i in 0..2 {
            let p = a.hands[i];
            let q = b.hands[1 - i];
            close(p.stroke.unwrap_or(-1.), q.stroke.unwrap_or(-1.));
            close(p.closure.unwrap_or(-1.), q.closure.unwrap_or(-1.));
            for (v, w) in a.log[i].iter().zip(&b.log[1 - i]) {
                for (x, y) in [
                    (v.mass, w.mass),
                    (v.dial, w.dial),
                    (v.shaft, w.shaft),
                    (v.dose, w.dose),
                    (v.travel[0], w.travel[0]),
                    (v.travel[1], w.travel[1]),
                    (v.reply, w.reply),
                ] {
                    close(x, y);
                }
            }
        }
        close(
            a.joint.angle() + b.joint.angle(),
            std::f64::consts::FRAC_PI_2,
        );
        close(a.joint.speed(), -b.joint.speed());
        close(a.account.brake, b.account.brake);
    }
}
