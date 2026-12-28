#![forbid(unsafe_code)]
use aether_bellows::{
    optics::{brighter, opposed, From, Front, Reader},
    press::{deliver, listen, point, E},
    Load,
};
use std::f64::consts::PI;

fn bond(alpha: f64) -> Reader {
    let r = point();
    r.bind(PI * alpha / r.period(E), 0., Load::default())
        .unwrap()
}
fn near(x: f64, y: f64, t: f64) {
    assert!((x - y).abs() < t, "{x} vs {y}");
}

#[test]
fn reflection_stops_smoothly_inside_the_face() {
    let r = point();
    let tau = r.period(E);
    let (mut slow, mut peak, mut first) = (f64::INFINITY, 0_f64, true);
    let x = r
        .expose(opposed(E, 0.), tau / 1024., |s| {
            assert_eq!(s.drift, 0.);
            assert_eq!(s.thrust[0], -s.thrust[1]);
            assert_eq!(s.speed[0], -s.speed[1]);
            let speed = s.speed[0].abs();
            slow = slow.min(speed);
            peak = peak.max(s.depth[0]);
            if first {
                assert_eq!(s.thrust[0], 0.);
                first = false;
            }
        })
        .unwrap();
    assert!(slow < 1e-8);
    near(peak, E / r.force, 1e-12);
    near(x.passage[0].turn, tau / 2., 1e-13);
    near(x.passage[0].exit, tau, 1e-13);
    assert_eq!(x.outgoing[0], x.outgoing[1]);
    near(x.outgoing[0], E, 2e-15);
    assert!(x.end.ledger.max_de < 1e-14 && x.end.ledger.max_dp == 0.);
}

#[test]
fn changing_the_storage_order_cannot_pick_a_side() {
    for r in [point(), bond(1.), bond(2.)] {
        let t = r.period(E);
        for gap in [0., 0.125, 0.5, 0.875, 1.5] {
            let pair = opposed(E, gap * t * r.c);
            let x = r.expose(pair, t / 256., |_| {}).unwrap();
            let y = r.expose([pair[1], pair[0]], t / 256., |_| {}).unwrap();
            let z = r
                .expose(opposed(E, -gap * t * r.c), t / 256., |_| {})
                .unwrap();
            for i in 0..2 {
                near(x.outgoing[i], y.outgoing[1 - i], 2e-16);
                near(x.outgoing[i], z.outgoing[1 - i], 2e-16);
            }
            let [a, b] = x.outgoing;
            near(a - b, r.c * r.mass * x.end.drift, 1e-16);
            if gap == 0. {
                assert_eq!(a, b);
            } else {
                assert!(a > b);
            }
            if gap == 0.125 {
                assert!(x.last_entry.rate[1] > 0. && x.last_entry.depth[1] > 0.);
            }
            if gap == 0.875 {
                assert!(x.last_entry.rate[1] < 0. && x.last_entry.depth[1] > 0.);
            }
        }
    }
}

#[test]
fn the_limit_depends_on_which_interval_is_removed_first() {
    let r = point();
    let t = r.period(E);
    let read = |p: Reader, gap: f64| {
        let x = p
            .expose(opposed(E, gap * r.c * t), p.period(E) / 512., |_| {})
            .unwrap();
        let [l, h] = x.outgoing;
        l - h
    };
    let finite = read(r, 1. / 512.);
    let hard = read(
        Reader {
            force: 1024. * r.force,
            ..r
        },
        1. / 512.,
    );
    assert!(finite > 0. && finite * 200. < hard);
    near(hard, 4.763573073565e-7, 2e-15);
    assert_eq!(read(r, 0.), 0.);
    let p = bond(0.);
    near(read(p, 0.5), 0., 2e-15);
}

#[test]
fn the_same_internal_motion_hides_opposite_orders() {
    let r = bond(1.);
    let t = r.period(E);
    let read = |u, g| r.ringing(u, opposed(E, g * r.c * t), t / 512.).unwrap();
    let diff = |u| {
        let [a, b] = read(u, 0.5).outgoing;
        a - b
    };
    assert!(diff(-0.011) < 0. && diff(-0.009) > 0.);
    let a = read(-0.009828485, 0.5);
    let b = read(-0.009828485, -0.5);
    assert!(a.passage[0].entry > a.passage[1].entry && b.passage[0].entry < b.passage[1].entry);
    for x in [a, b] {
        assert!(x.last_entry.t < x.passage[0].exit.min(x.passage[1].exit));
        assert_eq!(brighter(x.outgoing, 2_f64.powi(-36)).unwrap(), "tie");
    }
    near(a.outgoing[0], b.outgoing[0], 3e-14);
    near(a.outgoing[1], b.outgoing[1], 3e-14);
}

#[test]
fn one_mode_and_two_halves_pay_the_same_total_only_on_the_free_point() {
    let e = 2. * E;
    let side = |energy, gap| Front {
        from: From::Left,
        energy,
        gap,
    };
    for r in [point(), bond(1.)] {
        let t = r.period(E);
        let one = r.expose([side(e, 0.)], t / 512., |_| {}).unwrap();
        let pair = r
            .expose([side(E, 0.), side(E, 0.5 * t * r.c)], t / 512., |_| {})
            .unwrap();
        for (v, q, w) in [
            (one.end.drift, one.vibration, one.outgoing[0]),
            (
                pair.end.drift,
                pair.vibration,
                pair.outgoing.iter().sum::<f64>(),
            ),
        ] {
            near(
                (r.c + v).powi(2) - r.c.powi(2),
                (4. * e - 2. * q) / r.mass,
                5e-12,
            );
            near(r.mass * v, (e + w) / r.c, 1e-16);
        }
        let dv = (one.end.drift - pair.end.drift).abs();
        if one.vibration == 0. {
            assert!(dv < 1e-13);
        } else {
            assert!(dv > 1e-7);
        }
    }
}

#[test]
fn the_load_can_start_only_after_both_replies_have_left() {
    for n in [128, 256, 512] {
        let a = deliver(1.5, 0., 0.95e-6, n).unwrap();
        let b = deliver(1.5, 0., 1.25e-6, n).unwrap();
        assert_eq!(a.first.outgoing, b.first.outgoing);
        assert_eq!(a.first.release.ledger.work, 0.);
        assert!(a.first.end.ledger.work > 0.);
        assert_eq!(b.first.end.ledger.work, 0.);
        let release = a.first.release;
        let amplitude = release
            .compression
            .hypot(release.closing * point().period(E) / PI);
        assert!((0.95e-6..1.25e-6).contains(&amplitude));
        assert_eq!(listen(a.first.outgoing).unwrap(), "T");
        let quiet = a.finish("original").unwrap();
        let early = a.finish("copy").unwrap();
        let late = a.finish_at("copy", 2.).unwrap();
        use aether_bellows::press::future_bound;
        assert_eq!(early.cost, late.cost);
        assert_eq!(future_bound(early.bodies, 0.95e-6), 0.);
        assert!(late.ledger.work > 10. * (quiet.ledger.work + future_bound(quiet.bodies, 0.95e-6)));
        assert_eq!(
            future_bound(b.finish("original").unwrap().bodies, 1.25e-6),
            0.
        );
        assert_eq!(future_bound(b.finish("copy").unwrap().bodies, 1.25e-6), 0.);
        assert!(
            early.ledger.work < quiet.ledger.work && late.ledger.work > quiet.ledger.work * 80.
        );
        assert_eq!(b.finish("original").unwrap().ledger.work, 0.);
        assert_eq!(b.finish("copy").unwrap().ledger.work, 0.);
        assert!(b.finish_at("copy", 2.).unwrap().ledger.work > 0.);
    }
}

#[test]
fn broken_apparatus_and_an_early_cut_have_no_optical_record() {
    let r = point();
    let t = r.period(E);
    assert!(r
        .follow(opposed(E, 0.), t / 128., Some(0.5 * t), |_| {})
        .is_err());
    assert!(r.expose(opposed(E, f64::NAN), t / 128., |_| {}).is_err());
    assert!(r.expose(opposed(0., 0.), t / 128., |_| {}).is_err());
    assert!(r.expose(opposed(E, 0.), t, |_| {}).is_err());
    assert!(r.ringing(0., opposed(E, 0.), t / 128.).is_err());
    assert!(r.bind(-1., 0., Load::default()).is_err());
    assert!(deliver(1., 0., f64::NAN, 256).is_err());
    assert!(deliver(0., 0., 0., 256).unwrap().finish("wait").is_err());
}
