#![forbid(unsafe_code)]
use aether_whorl::{
    contact::Mount,
    enclose::{certify, Bound, SCALE},
    light::Past,
    release::{Query, Silence, WIDTH},
    trial::Trial,
    Pair,
};
use std::f64::consts::{FRAC_PI_4, PI};

fn holds(x: Bound, f: f64) -> bool {
    (x.lo..=x.hi).contains(&((f * SCALE as f64).round() as i128))
}

#[test]
fn neither_a_pinned_nor_a_fitted_split_predicts_both_orders() {
    let c = certify().unwrap();
    let p = Trial::FORWARD.run(512).unwrap().prepared.ledger();
    for (b, x) in c
        .prior
        .into_iter()
        .zip([p.work.0, p.work.1, p.mixed.0, p.mixed.1])
    {
        assert!(holds(b, x))
    }
    for (i, t) in [Trial::FORWARD, Trial::REVERSE].into_iter().enumerate() {
        for (width, bounds, label) in [(0.3, c.short[i], ["B", "C"]), (1., c.long[i], ["BC", "CB"])]
        {
            let r = Trial { length: width, ..t }.run(512).unwrap();
            assert_eq!(r.passage.label(), label[i]);
            let w = r.end.ledger().work;
            assert!(holds(bounds[0], w.0) && holds(bounds[1], w.1));
        }
        let w = t.run(512).unwrap().end.ledger().work;
        let v = w - p.work;
        let order = (v.0 / (1. - p.work.0)) > (v.1 / (1. - p.work.1));
        assert_eq!(order, i == 1);
        assert!(holds(
            c.static_race[i],
            v.0 * (1. - p.work.1) - v.1 * (1. - p.work.0)
        ));
        let pinned = Trial {
            mount: Mount::LOCKED,
            ..t
        }
        .run(512)
        .unwrap();
        assert_eq!(pinned.passage.label(), "CB")
    }
    assert!(c.static_race[0].hi < 0 && c.static_race[1].lo > 0)
}

#[test]
fn a_dark_wait_writes_the_phase_without_any_new_input() {
    for i in 0..3 {
        let t = Trial {
            length: 0.3,
            delay: i as f64 * PI / 10.,
            ..Trial::FORWARD
        }
        .run(512)
        .unwrap();
        assert_eq!(t.passage.label(), ["B", "C", "B"][i]);
        assert_eq!(t.before.ledger().work, t.prepared.ledger().work);
        assert!((t.before.motion().angle - i as f64 * PI / 2.).abs() < 1e-8)
    }
}

#[test]
fn four_inquiries_select_a_load_using_only_returned_energy() {
    let b = certify().unwrap().weak().unwrap();
    for past in [Past::Positive, Past::Negative] {
        for query in [Query::Level, Query::Reversed] {
            let mut coefficient = Vec::new();
            for a in [0.125, 0.0625, 0.03125, 1. / 1024.] {
                let r = query.illuminate(past, a, Mount::FREE, 1024).unwrap();
                let d = Silence::after(r.end).unwrap();
                let (name, t) = d.sole().unwrap().unwrap();
                let before = d.at(t * 0.99).unwrap();
                let after = d.at(t * 1.01).unwrap();
                assert!(before.0.max(before.1) < 1. && after.0.max(after.1) > 1.);
                assert_eq!(
                    name == "sum",
                    (query == Query::Reversed) ^ (past == Past::Negative)
                );
                let f = d.limit();
                assert!(f.0.max(f.1) > b.selected_floor.lo as f64 / SCALE as f64);
                assert!(f.0.min(f.1) < b.other_ceiling.hi as f64 / SCALE as f64);
                assert!((f.sum() - r.end.ledger().incident / 2.).abs() < 1e-9);
                assert_eq!(r.passage.label(), "none");
                // If both receiving loads were empty before this inquiry,
                // even collecting their entire combined supply would fail.
                assert!(f.sum() - r.prepared.ledger().mixed.sum() < 1.);
                coefficient.push(a * a * t);
            }
            let target = match query {
                Query::Level => 0.515658,
                Query::Reversed => 2.443526,
            };
            assert!((coefficient[3] - target).abs() < 1e-5);
        }
    }
}

#[test]
fn half_a_right_angle_loses_both_exits_with_the_same_spin_loss() {
    for profile in [Query::Level, Query::Reversed] {
        let run = |angle| {
            profile
                .through(
                    Past::Positive,
                    Pair::axis(angle) * 0.125,
                    WIDTH,
                    Mount::FREE,
                    512,
                )
                .unwrap()
        };
        let x = run(0.);
        let y = run(FRAC_PI_4);
        assert!(Silence::after(x.end).unwrap().sole().unwrap().is_some());
        assert!(Silence::after(y.end).unwrap().sole().unwrap().is_none());
        assert!((x.end.kinetic() - y.end.kinetic()).abs() < 1e-9);
        assert!((x.end.motion().q.norm2() - y.end.motion().q.norm2()).abs() < 1e-9);
    }
}

#[test]
fn the_meter_runs_during_the_past_and_during_the_wait() {
    let t = Query::Level
        .illuminate(
            Past::Positive,
            1. / 64.,
            Mount::new(0.07, 0.01).unwrap(),
            1024,
        )
        .unwrap();
    let d = Silence::after(t.end).unwrap();
    assert!(t.prepared.ledger().witness > 0.);
    assert_eq!(d.sole().unwrap(), None);
    let a = t.end.ledger();
    let tail = t.end.tail().unwrap();
    assert!((d.limit().sum() + a.work.sum() + a.witness + tail.witness - a.incident).abs() < 1e-9);
}

#[test]
fn a_moving_crease_guide_can_switch_or_suppress_the_same_question() {
    use aether_crease::guide::Slide;
    let e = 0.125;
    for (k, port) in [
        (0.375, Some("sum")),
        (0.5, None),
        (0.75, Some("difference")),
    ] {
        let v = (1. - k) / (1. + k);
        let m = Slide::new(4. * e * e * k / v, 0.)
            .unwrap()
            .response(2. * e * e, 0.)
            .unwrap();
        assert!((k - m.k).abs() < 1e-14);
        let f = |a, width| {
            let c = Query::Level
                .through(Past::Positive, Pair(a, 0.), width, Mount::FREE, 512)
                .unwrap();
            let p = Silence::after(c.end).unwrap().sole().unwrap().map(|x| x.0);
            (p, c.end.ledger().incident)
        };
        let active = f(m.reflect(e), WIDTH / m.k);
        let matched = f(-k.sqrt() * e, WIDTH);
        assert!((active.1 - matched.1).abs() < 1e-10);
        assert_eq!(active.0, port);
        assert_eq!(matched.0, Some("difference"));
    }
}

#[test]
fn a_complete_free_revolution_cancels_the_first_order_term_only() {
    let mut last = 0.;
    for e in [1. / 16., 1. / 32., 1. / 64., 1. / 128.] {
        let width = 4. * WIDTH;
        let r = Query::Level
            .through(Past::Positive, Pair(e, 0.), width, Mount::FREE, 2048)
            .unwrap();
        let q = r.end.motion().q * e.powi(-3);
        let d = Silence::after(r.end).unwrap();
        let (port, t) = d.sole().unwrap().unwrap();
        assert_eq!(port, "difference");
        if last > 0. {
            assert!((62. ..65.).contains(&(t / last)))
        }
        last = t;
        let target = Pair(
            -2. * width * width / (0.07 * 25.),
            6. * width / (0.07 * 125.),
        );
        assert!((q - target).norm2().sqrt() < 8. * e * e)
    }
}

#[test]
fn a_limit_is_not_a_turn_at_infinity() {
    let x = Silence {
        initial: Pair(0.5, 0.),
        remaining: Pair(0.5, 0.99),
        decay: 0.1,
    };
    assert_eq!(x.times().unwrap(), [None, None]);
    assert!(x.at(f64::NAN).is_err() && x.at(-1.).is_err());
    assert!(Query::Level
        .illuminate(Past::Positive, 0., Mount::FREE, 512)
        .is_err());
    assert!(Silence::after(Trial::FORWARD.run(1024).unwrap().prepared).is_err());
}
