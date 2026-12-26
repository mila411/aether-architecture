#![forbid(unsafe_code)]
use aether_selvage::{
    experiment::{rig, CARRIAGE},
    solver::{compose, observe},
    source::{Source, Stroke},
};
use aether_shuttle::{
    bridge::{dark::coast, *},
    shuttle::{self, FEE, STROKE, TURN},
    Pair,
};

fn setup(m: Material, d: f64) -> Bridge {
    Bridge::new(
        m,
        d,
        Installation {
            price: STROKE,
            report: FEE,
            ..Installation::SEPARATE
        },
    )
}
fn run(b: Bridge, f: &Feed, n: usize) -> Run {
    b.run(f, n, 16., false, |_| {}).unwrap()
}
fn same(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-10, "{a} versus {b}")
}
#[test]
fn neither_contact_can_see_the_others_current_input() {
    let b = setup(CARRIAGE, 1.);
    let mut original = vec![];
    let f = Feed::oblique(TURN).unwrap();
    b.run(&f, 128, 16., false, |x| original.push(x)).unwrap();
    for (side, delay, filing) in [
        (Side::Left, 1.25, 1. / 0.75),
        (Side::Right, 0.75, 1. / 1.25),
    ] {
        let q = f.clone().then(side, 7., 0.5, Pair(0.2, 0.55)).unwrap();
        let mut index = 0;
        let mut later = false;
        b.run(&q, 128, 16., true, |x| {
            let old = original[index];
            index += 1;
            let (p, r) = if side == Side::Left {
                (x.right, old.right)
            } else {
                (x.left, old.left)
            };
            if x.time <= 7. + filing + delay {
                assert_eq!(p, r)
            } else {
                later |= p.bearing != r.bearing
            }
        })
        .unwrap();
        assert!(later);
    }
}

#[test]
fn local_order_is_irrelevant_and_all_three_lines_balance() {
    for id in ["whorl", "free", "moving"] {
        let m = rig(id).unwrap();
        let mut s = setup(m, 1.);
        for load in [Installation::JOINED, Installation::SEPARATE] {
            s.meter = Installation {
                report: FEE,
                ..load
            };
            let f = Feed::whorl(Source::REVERSED, 128).unwrap();
            let mut a = vec![];
            let forward = s.run(&f, 128, 16., false, |x| a.push(x)).unwrap();
            let mut i = 0;
            let next = s
                .run(&f, 128, 16., true, |x| {
                    assert_eq!(x, a[i]);
                    let l = x.left.shaft;
                    let r = x.right.shaft;
                    same(x.plus.report, l.sent - r.heard);
                    same(x.minus.report, r.sent - l.heard);
                    same(
                        x.left.ledger.outgoing.sum(),
                        l.work + l.sent + r.work + r.sent + x.plus.load,
                    );
                    assert!(x.balance(m).abs() < 1e-11 && x.gap() < 1e-11);
                    i += 1;
                })
                .unwrap();
            assert_eq!(forward.end, next.end);
            assert!(next.peak < 1e-11 && next.compatibility < 1e-11);
        }
    }
}
#[test]
fn crossing_the_clamped_divider_delays_both_outputs_differently() {
    let m = Material {
        start: Pair(0., 0.),
        ..Material::WHORL
    };
    let b = setup(m, 1.);
    let mut saw = false;
    let r = b
        .run(&Feed::oblique(0.).unwrap(), 64, 6., false, |x| {
            let t = x.time;
            let l = (t - 1.).clamp(0., 1.);
            let r = (t - 3.).clamp(0., 1.);
            same(x.left.shaft.work, l * b.meter.kept());
            same(x.right.shaft.work, r * b.meter.kept());
            if (2. ..3.).contains(&t) {
                saw |= x.plus.load > 0.
            }
        })
        .unwrap();
    assert!(saw);
    same(
        r.end.left.shaft.receipt.unwrap(),
        r.end.right.shaft.first.unwrap() + 1.,
    );
    same(
        r.end.right.shaft.receipt.unwrap(),
        r.end.left.shaft.first.unwrap() + 1.,
    );
}

#[test]
fn a_short_span_approaches_the_old_point_instrument() {
    let calibration = Source::calibration(512, 1., 0., TURN).unwrap();
    let f = Feed::oblique(TURN).unwrap();
    let (twin, score) = compose(CARRIAGE, TURN, 512).unwrap();
    let copy = Feed::replay(score);
    let m = CARRIAGE;
    let refp = observe(&calibration, m, 12., 1024, |_| {}).unwrap().end;
    let mut last = Pair(1., 1.);
    for d in [1., 0.25, 0.0625, 0.015625, 0.00390625] {
        let calc = |m, f: &Feed| {
            Bridge::new(m, d, Installation::SEPARATE)
                .run(f, 1024, 12., false, |_| {})
                .unwrap()
                .end
        };
        let x = calc(m, &f);
        let y = calc(twin, &copy);
        let angles = |p: Frame| Pair(p.left.bearing.angle, p.right.bearing.angle);
        let error = (angles(x) - refp.motion.angle).norm2().sqrt();
        let replay = (angles(x) - angles(y)).norm2().sqrt();
        assert!(error < last.0 && replay < last.1);
        if d == 1. {
            assert!(replay > 0.2)
        }
        last = Pair(error, replay);
    }
    assert!(last.0 < 0.001 && last.1 < 0.0005);
}
#[test]
fn a_moving_source_profile_matches_the_flat_control() {
    let b = setup(CARRIAGE, 1.);
    let x = Feed::oblique(0.).unwrap();
    let y = Feed::whorl(
        Source {
            stroke: Stroke::Crossed,
            ..Source::LEVEL
        },
        256,
    )
    .unwrap();
    let a = run(b, &x, 128);
    let r = run(b, &y, 128);
    same((a.end.work() - r.end.work()).norm2().sqrt(), 0.);
    same(a.end.left.bearing.angle, r.end.left.bearing.angle);
}
#[test]
fn the_dark_copy_needs_the_whole_intervening_history() {
    let x = coast(128, false, false, |_| {}).unwrap();
    let y = coast(128, true, false, |_| {}).unwrap();
    let z = coast(128, false, true, |r| {
        if r.time <= 2.37 {
            assert!(r.left < 1e-10)
        }
        if r.time <= 3.37 {
            assert!(r.right < 1e-10)
        }
    })
    .unwrap();
    assert!(
        x.worst.left.max(x.worst.right) < 1e-11
            && x.worst.slide < 1e-11
            && x.worst.work < 1e-11
            && x.worst.returned < 1e-11
    );
    same((x.carried - y.carried).norm2().sqrt(), 0.);
    same(x.initial.1, y.initial.1);
    for i in 0..2 {
        same((x.moment[i] - y.moment[i]).norm2().sqrt(), 0.)
    }
    assert!(y.worst.left > 0.05 && y.worst.right > 0.03 && y.worst.work > 0.001);
    assert!(z.worst.left > 0.3 && z.worst.right > 0.15 && z.worst.work > 0.12);
    for r in [x, y, z] {
        assert!(r.peak < 1e-11 && r.compatibility < 1e-11)
    }
}

#[test]
fn an_off_grid_inquiry_does_not_reveal_a_retuned_slide() {
    for id in ["fixed", "moving"] {
        let base = setup(rig(id).unwrap(), 1.);
        let mut original = vec![];
        let n = 128;
        let (b, f) = shuttle::release(base, n, true).unwrap();
        b.run(&f, n, 16., false, |x| original.push(x)).unwrap();
        for brakes in [false, true] {
            let (z, feed) = shuttle::release(base.stationary(brakes).unwrap(), n, true).unwrap();
            let mut i = 0;
            let mut peak = 0f64;
            let mut heat = 0f64;
            let mut stretch = 0f64;
            let mut back = 0f64;
            z.run(&feed, n, 15., true, |x| {
                let l = original[i].left;
                let r = original[i + n / 4].right;
                if brakes || id == "fixed" {
                    for (s, t, a) in [(l, x.left, 0.75), (r, x.right, 1.25)] {
                        same((s.bearing.plane - t.bearing.plane).norm2().sqrt(), 0.);
                        same((s.bearing.near - t.bearing.near).norm2().sqrt(), 0.);
                        same(s.bearing.angle, t.bearing.angle);
                        same(s.bearing.rate, t.bearing.rate);
                        same(s.bearing.slide / a, t.bearing.slide);
                        same(s.shaft.work, t.shaft.work);
                        same(s.shaft.heard, t.shaft.heard);
                        same(s.shaft.sent, t.shaft.sent);
                        same(s.shaft.catch, t.shaft.catch);
                        heat = heat.max(t.ledger.optical);
                        stretch = stretch.max((s.bearing.slide - t.bearing.slide).abs());
                        back = back.max(((2. - a) * s.ledger.reflected - t.ledger.reflected).abs());
                    }
                }
                peak = peak
                    .max((r.bearing.rate - x.right.bearing.rate).abs())
                    .max((l.bearing.angle - x.left.bearing.angle).abs());
                i += 1;
            })
            .unwrap();
            if id == "moving" && brakes {
                assert!(heat > 0.01 && stretch > 0.1 && back > 1e-6);
            }
            if id == "moving" && !brakes {
                assert!(peak > 0.0001)
            }
        }
    }
}
#[test]
fn zero_and_invalid_controls() {
    let m = setup(Material::FREE, 1.);
    assert_eq!(run(m, &Feed::empty(), 128).end.work(), Pair::ZERO);
    assert!(Feed::oblique(0.)
        .unwrap()
        .then(Side::Left, 1. + 1e-14, 1., Pair::ZERO)
        .is_err());
    assert!(Feed::oblique(f64::NAN).is_err());
    let mut z = m;
    z.origins.0 = -2.;
    assert!(z.run(&Feed::empty(), 128, 1., false, |_| {}).is_err());
    assert!(m.retune(0.9, true).is_err());
    assert!(m
        .run(&Feed::empty(), 128, 0.5, false, |_| {})
        .unwrap()
        .outcome(0.)
        .is_err());
}
