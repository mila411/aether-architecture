#![forbid(unsafe_code)]
use aether_selvage::{
    experiment::{horizon, listen, rig, wire, CARRIAGE, MARGIN},
    law::Material,
    load::Installation,
    solver::{observe, run, Frame, Reading},
    source::{Source, Stroke},
    Pair,
};
use aether_whorl::{light::Past, release::Silence};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

const N: usize = 128;
fn check(x: f64, y: f64, e: f64) {
    assert!((x - y).abs() < e, "{x} vs {y}")
}
fn both(x: Pair, y: Pair, e: f64) {
    check(x.0, y.0, e);
    check(x.1, y.1, e)
}
fn trial(m: Material, s: Source, meter: Installation) -> Reading {
    let l = s.prepare(256).unwrap();
    let r = run(&l, m, meter, horizon(s.stroke), N, |_| {}).unwrap();
    assert!(r.peak_error < 0.000002);
    let p = r.end.payment;
    check(p.work.sum() + p.sent.sum(), r.end.ledger.loads.sum(), 2e-12);
    r
}

#[test]
fn locked_flights_recover_whorl_with_one_unit_of_travel() {
    for past in [Past::Positive, Past::Negative] {
        for stroke in [Stroke::Level, Stroke::Reversed] {
            let s = Source {
                past,
                stroke,
                ..Source::LEVEL
            };
            let light = s.prepare(256).unwrap();
            let r = trial(Material::WHORL, s, Installation::SEPARATE);
            let d = Silence::after(light.end()).unwrap();
            both(
                r.end.ledger.loads,
                d.at(r.end.time - light.last() - 1.).unwrap(),
                2e-8,
            );
            for (actual, expected) in r.marks.0.into_iter().zip(d.times().unwrap()) {
                assert_eq!(actual.is_some(), expected.is_some());
                if let Some(t) = expected {
                    check(actual.unwrap(), 1. + light.last() + t, 0.00001)
                }
            }
        }
    }
}

#[test]
fn the_straight_rig_loses_both_turns_and_any_divider_offset_still_fails() {
    for s in [Source::LEVEL, Source::REVERSED] {
        let r = trial(Material::FREE, s, Installation::SEPARATE);
        assert_eq!(r.outcome(MARGIN), Ok("none"));
        assert!(r.end.ledger.extremes().0 + r.remaining < 0.96);
        assert!(r.end.ledger.loads.sum() > 1.45);
        assert!((r.end.motion.stretch.0 - r.end.motion.stretch.1).abs() > 0.1);
        assert!(r.end.motion.angle.0.abs() > 0.4 && r.end.motion.angle.1.abs() > 0.1);
    }
}

#[test]
fn same_stresses_can_complete_either_job_or_neither() {
    let base = trial(Material::DAMPED, Source::LEVEL, Installation::SEPARATE);
    let w = base.end.ledger;
    for (d, label) in [(0., "B"), (FRAC_PI_4, "none"), (FRAC_PI_2, "A")] {
        let m = Material {
            start: Pair(d, 0.),
            ..Material::DAMPED
        };
        let r = trial(m, Source::LEVEL, Installation::SEPARATE);
        assert_eq!(r.outcome(MARGIN), Ok(label));
        both(r.end.ledger.loads, w.turned(d), 2e-12);
        both(r.end.motion.stretch, base.end.motion.stretch, 1e-13);
        both(r.end.motion.rate, base.end.motion.rate, 1e-13);
    }
    let r = trial(
        Material {
            brake: 0.2,
            ..Material::FREE
        },
        Source::LEVEL,
        Installation::SEPARATE,
    );
    assert_eq!(r.outcome(MARGIN), Ok("none"));
}

#[test]
fn the_whole_power_record_can_hide_spin_while_the_signed_velocity_exposes_it() {
    let m = Material {
        length: Pair(1., 1.25),
        mobility: Pair(0.25, 0.5),
        ..Material::FREE
    };
    let mut samples = vec![];
    let plus = Source::LEVEL.prepare(256).unwrap();
    let minus = Source {
        past: Past::Negative,
        ..Source::LEVEL
    }
    .prepare(256)
    .unwrap();
    observe(&plus, m, 72., N, |f| samples.push(f)).unwrap();
    let mut seen = 0.;
    let mut order = samples.into_iter();
    observe(&minus, m, 72., N, |b| {
        let a = order.next().unwrap();
        let field = |f: Frame, l: &aether_selvage::source::Light| {
            f.motion.meet(m, l.field(f.launch(m)).unwrap()).unwrap()
        };
        let (u, v) = (field(a, &plus), field(b, &minus));
        both(u.flux.loads, v.flux.loads, 1e-12);
        both(a.ledger.loads, b.ledger.loads, 1e-12);
        both(a.motion.stretch, b.motion.stretch, 1e-12);
        check(a.motion.angle.1, -b.motion.angle.1, 1e-12);
        check(u.outgoing[0].1, -v.outgoing[0].1, 1e-12);
        seen += u.outgoing[0].1.abs();
    })
    .unwrap();
    assert!(order.next().is_none() && seen > 1.);
}

#[test]
fn compensate_the_input_by_the_opposite_plate_turn() {
    let d = 0.713;
    let l = Source::REVERSED.prepare(256).unwrap();
    let t = l.clone().turn_c(d).unwrap();
    let m = Material::FREE;
    let n = Material {
        start: Pair(0., -d),
        ..m
    };
    for cut in [1.5, 6.3, 9.236, 22.7, 96.] {
        let a = observe(&l, m, cut, N, |_| {}).unwrap().end;
        let b = observe(&t, n, cut, N, |_| {}).unwrap().end;
        let c = a.motion.meet(m, l.field(a.launch(m)).unwrap()).unwrap();
        let e = b.motion.meet(n, t.field(b.launch(n)).unwrap()).unwrap();
        for j in 0..2 {
            both(c.outgoing[j], e.outgoing[j], 1e-10)
        }
        both(a.motion.stretch, b.motion.stretch, 1e-11);
        both(a.ledger.loads, b.ledger.loads, 1e-11);
    }
    let c = observe(&l, m, 96., N, |_| {}).unwrap().end;
    let e = observe(&t, m, 96., N, |_| {}).unwrap().end;
    assert!((c.ledger.loads - e.ledger.loads).norm2() > 0.0001);
}

#[test]
fn crossed_rays_agree_exactly_with_the_stationary_replacement() {
    let s = Source {
        stroke: Stroke::Crossed,
        ..Source::LEVEL
    };
    for m in [CARRIAGE, CARRIAGE.stationary_twin().unwrap()] {
        let r = trial(m, s, Installation::SEPARATE);
        both(r.end.ledger.loads, Pair(9. / 25., 25. / 41.), 1e-11);
        assert_eq!(r.end.motion.angle, Pair::ZERO);
    }
}

#[test]
fn the_difference_needs_both_path_motion_and_reflection() {
    let source = Source::LEVEL;
    for rig in [
        Material {
            mobility: Pair::ZERO,
            ..CARRIAGE
        },
        Material {
            inverse: Pair::ZERO,
            ..CARRIAGE
        },
    ] {
        let a = trial(rig, source, Installation::SEPARATE);
        let b = trial(
            rig.stationary_twin().unwrap(),
            source,
            Installation::SEPARATE,
        );
        both(a.end.ledger.loads, b.end.ledger.loads, 1e-10);
        both(a.end.motion.angle, b.end.motion.angle, 1e-10);
    }
    let a = trial(CARRIAGE, source, Installation::SEPARATE);
    let b = trial(
        CARRIAGE.stationary_twin().unwrap(),
        source,
        Installation::SEPARATE,
    );
    assert_eq!(a.outcome(MARGIN), Ok("B"));
    assert_eq!(b.outcome(MARGIN), Ok("none"));
    check(a.end.ledger.loads.1, 1.01953591, 1e-6);
    check(b.end.ledger.loads.1, 0.98607868, 1e-6);
    assert!(b.end.ledger.loads.1 + b.remaining < 0.987);
    assert_eq!(
        observe(&source.prepare(256).unwrap(), CARRIAGE, 10., N, |_| {})
            .unwrap()
            .outcome(MARGIN),
        Ok("open")
    );
}

#[test]
fn letters_cost_part_of_every_incomplete_turn() {
    for (stroke, toll, name, input) in [
        (Stroke::Level, 1. / 32., "fast", "WT"),
        (Stroke::Reversed, 1. / 32., "slow", "TW"),
        (Stroke::Reversed, 1. / 16., "none", "T"),
        (Stroke::Clipped, 1. / 32., "none", "T"),
        (Stroke::Closed, 1. / 32., "none", "T"),
        (Stroke::Level, 0., "fast", "T"),
    ] {
        let device = Installation {
            report: toll,
            ..Installation::JOINED
        };
        let l = Source {
            stroke,
            ..Source::LEVEL
        }
        .prepare(256)
        .unwrap();
        let (r, receiver) = listen(&l, Material::FREE, device, horizon(stroke), N, |_| {}).unwrap();
        assert_eq!(r.outcome(MARGIN), Ok(name));
        assert_eq!(wire(r, &receiver, 60.).unwrap(), input);
        let p = r.end.payment;
        both(p.heat + p.delivered, p.sent, 1e-12);
        if toll > 0. {
            assert!(p.sent.0 > 0. && p.sent.1 > 0.)
        }
        for j in 0..2 {
            let predicted = r.marks.0[j].and_then(|t| device.notice(t));
            assert_eq!(receiver.arrivals[j].is_some(), predicted.is_some());
            if let Some(x) = predicted {
                check(receiver.arrivals[j].unwrap(), x, 1e-7)
            }
        }
    }
}

#[test]
fn old_light_alone_and_calibrated_objects_are_necessary_controls() {
    let m = Material {
        start: Pair(FRAC_PI_4, 0.),
        ..Material::DAMPED
    };
    let s = Source {
        stroke: Stroke::Clipped,
        ..Source::LEVEL
    };
    let a = trial(m, s, Installation::SEPARATE);
    assert_eq!(a.outcome(MARGIN), Ok("A"));
    let b = trial(
        Material::WHORL,
        Source {
            stroke: Stroke::Closed,
            ..s
        },
        Installation::JOINED,
    );
    assert_eq!(b.outcome(MARGIN), Ok("fast"));
    assert!(b.marks.0[0].unwrap() < 9.);
    let held = trial(
        rig("whorl").unwrap(),
        Source::REVERSED,
        Installation::JOINED,
    );
    assert_eq!(held.outcome(MARGIN), Ok("both"));
    let j = Installation {
        price: 1.,
        ..Installation::JOINED
    };
    assert_eq!(
        trial(Material::FREE, Source::LEVEL, j).outcome(MARGIN),
        Ok("none")
    );
}

#[test]
fn a_weak_angular_witness_can_double_the_wait_or_stop_the_job() {
    let j = Installation {
        report: 1. / 32.,
        ..Installation::JOINED
    };
    let x = |witness| {
        trial(
            Material::FREE,
            Source {
                witness,
                ..Source::REVERSED
            },
            j,
        )
    };
    let fast = x(0.);
    let late = x(0.0025);
    let end = x(0.005);
    assert_eq!(late.outcome(MARGIN), Ok("slow"));
    assert!(late.marks.0[1].unwrap() > 2. * fast.marks.0[1].unwrap());
    assert_eq!(end.outcome(MARGIN), Ok("none"));
}
