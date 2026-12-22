#![forbid(unsafe_code)]
//! Check that changing the live reader cannot silently detach the far
//! results from the original calibration. This test runs no wave sweep.
use aether_fathom::{lamp::*, observe::*, ruler::*, *};

#[test]
fn instruments_use_the_archived_near_fit() {
    let table = include_str!("../../../docs/fathom/fit.csv");
    for lane in LANES {
        let v = table
            .lines()
            .nth(lane.id + 1)
            .unwrap()
            .split(',')
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(v[0], lane.id as f64);
        assert_eq!([lane.lamp.work, lane.lamp.offset, lane.lamp.delay], v[1..4]);
        assert_eq!([lane.pitch, lane.u, lane.v], v[6..9]);
    }
}

#[test]
fn two_paid_flashes_from_rest_make_eight_distinct_episodes() {
    let src = Source::new(7., 2., 1.5);
    let l = Law::new(0.2);
    let (mut guide, start, _) = src.start(l, 260);
    let mut events = vec![];
    let mut safe_steps = vec![];
    for t in start..=880 {
        let r = ridge(&guide);
        if r.islands == 0 && guide.clearance() > 0. {
            safe_steps.push(t);
        }
        record(&mut events, t, r);
        guide.step();
    }
    assert_eq!(events.len(), 8);
    for w in events.windows(2) {
        assert_eq!(w[0].most, 1);
        assert!(w[0].r.place < w[1].r.place);
        assert!(safe_steps
            .iter()
            .any(|&t| t >= w[0].end && t + 1 < w[1].begin))
    }
    assert!(events[7].end <= 880);
    assert!((guide.energy() - 14.).abs() < 0.02)
}

#[test]
fn a_single_deposit_cannot_reach_the_ridge() {
    let mut a = Line::new(Law::new(0.2), 230);
    inject(&mut a, 0., 7., 1.);
    for _ in 0..800 {
        assert!(a.clearance() > 0.);
        a.step();
    }
}

#[test]
fn shortening_the_unit_leaves_every_local_mark_unchanged() {
    let law = Law::new(0.1);
    let mut a = Line::new(law, 200);
    let mut b = Line::new(
        Law {
            h: 0.05,
            speed: 0.5,
            ..law
        },
        200,
    );
    for t in 0..600 {
        if t == 0 || t == 60 {
            let x = if t == 0 { 0. } else { 2. };
            inject(&mut a, x, 7., 1.);
            taper(&mut b, x / 2., 3.5, 1., 2.);
        }
        assert_eq!(a.sites, b.sites);
        a.step();
        b.step();
    }
    assert_eq!(a.energy(), b.energy() * 2.);
}
