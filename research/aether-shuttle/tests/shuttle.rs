#![forbid(unsafe_code)]
use aether_shuttle::{bridge::Shaft, shuttle::*};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-10, "{a} {b}")
}
#[test]
fn the_two_local_records_survive_an_exchange_of_order() {
    let mut earlier = false;
    let mut later = false;
    let target = race(0.25, STROKE, FEE, 3, 256).unwrap();
    for u in [-0.25, 0., 0.125, 0.25, 0.375] {
        let r = race(u, STROKE, FEE, 3, 256).unwrap();
        let end = r.run.end;
        let l = end.left.shaft;
        let h = end.right.shaft;
        earlier |= l.first < h.first;
        later |= l.first > h.first;
        close(l.receipt.unwrap(), h.first.unwrap() + 1. - u);
        close(h.receipt.unwrap(), l.first.unwrap() + 1. + u);
        close(r.run.rig.origins.0, target.run.rig.origins.0);
        close(r.run.rig.origins.1, target.run.rig.origins.1 + u - 0.25);
        for i in 0..2 {
            let m = &r.local[i];
            let z = &target.local[i];
            assert!(m.own < m.notice && m.notice < m.evidence);
            close(m.own.unwrap(), z.own.unwrap());
            close(m.notice.unwrap(), z.notice.unwrap());
            close(m.evidence.unwrap(), z.evidence.unwrap());
            close(m.catch, z.catch);
            assert_eq!(m.tokens, "SRTW");
            assert_eq!(m.wire(false), "WWT");
            assert_eq!(m.wire(true), "TW");
            let a = r.returns[i];
            close(a.delivered + a.flying + a.held, m.catch);
            assert!(a.arrival.unwrap() > [l, h][i].receipt.unwrap());
        }
    }
    assert!(earlier && later);
}
#[test]
fn free_reports_are_absent_and_a_larger_report_can_stop_its_own_turn() {
    let a = race(0.25, STROKE, 0., 3, 128).unwrap();
    let b = race(0.25, STROKE, FEE, 4, 128).unwrap();
    let c = race(0.25, STROKE, 2. * FEE, 4, 128).unwrap();
    for m in &a.local {
        assert!(m.own.is_some() && m.notice.is_none() && m.evidence.is_none());
    }
    for m in &b.local {
        assert_eq!(m.wire(true), "WT");
    }
    assert_eq!(c.run.outcome(1e-4).unwrap(), "right");
    assert!(c.local[0].own.is_none() && c.local[1].notice.is_none());
    assert!(c.local.iter().all(|r| r.evidence.is_none()));
}
#[test]
fn the_catch_is_part_of_the_work_and_cannot_be_spent_twice() {
    let s = Shaft {
        receipt: Some(1.),
        catch: 0.5,
        ..Shaft::default()
    };
    for t in [1., 1.5, 2., 3., 50.] {
        let q = discharge(s, 1., t, 0.5).unwrap();
        close(q.delivered + q.held + q.flying, 0.5);
        if t <= 2. {
            close(q.delivered, 0.)
        }
        assert!(q.arrival.is_none());
    }
    let zero = discharge(s, 1., 50., 0.25).unwrap();
    close(zero.arrival.unwrap(), 2. + 0.5 * 2f64.ln());
    assert!(discharge(s, 1., 0., 0.25).is_err());
}
