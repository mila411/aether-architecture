#![forbid(unsafe_code)]
use aether_loom::{
    cross::{trace, AFTER},
    flight::{exchange, prior, replay, Windows, N},
    lab::{First, Ring, Screen, RATE, READ, SPEED},
    probe::{check, gap},
    reader::{compare, read, Reading},
    recoil::{first, follow},
    shuttle::{grid, middle, selected, trial, Launch, Trial, WINDOW},
    Motion,
};

#[test]
fn a_live_shape_at_release_needs_a_new_birth() {
    let mut w = Ring::straight();
    w.0[0].x = -1.5;
    w.0[1].x = -1.5;
    w.0[0].y = 1.;
    w.0[1].y = -1.;
    for q in &mut w.0[2..] {
        q.x = 3. / 14.;
    }
    let mut screen = Screen::default();
    for k in 0..=READ {
        screen.read(k, &w);
    }
    assert_eq!(screen.spot[1].side, 1);
    assert!(screen.arrival(READ, READ).is_none());
    screen.read(17, &Ring::straight());
    for k in 18..=34 {
        screen.read(k, &w);
    }
    assert_eq!(screen.arrival(34, READ).unwrap().i, 1);
    screen.spot[7] = screen.spot[1];
    let tie = screen.arrival(34, READ).unwrap();
    assert_eq!((tie.ties, tie.side), (2, 0));
    assert_eq!(
        Reading {
            first: Some(tie),
            ..Default::default()
        }
        .result(),
        "tie1"
    );
}

#[test]
fn timestamps_cannot_be_chosen_after_the_signs_are_seen() {
    let first = Some(First {
        ties: 1,
        side: -1,
        i: 5,
        t: 22,
        ..First::default()
    });
    let second = Some(First {
        ties: 1,
        side: -1,
        i: 8,
        t: 58,
        ..First::default()
    });
    let mut r = Reading {
        first,
        second,
        quiet: Some(35),
        absent: true,
        gain: 0.5,
        ..Default::default()
    };
    assert_eq!(r.result(), "unresolved");
    r.lower = 1.;
    assert_eq!(r.result(), "repeat");
    assert_eq!(compare(r, r), "same_input");
    let mut p = r;
    p.first.as_mut().unwrap().side = 1;
    assert_eq!(compare(r, p), "same_output");
    p.second.as_mut().unwrap().side = 1;
    assert_eq!(compare(r, p), "repeat");
    p.first.as_mut().unwrap().i = 7;
    assert_eq!(p.result(), "overlap");
    assert_eq!(compare(r, p), "failed");
    r.gain = 0.499;
    assert_eq!(r.result(), "work");
}
#[test]
fn exceptional_thermal_case_differs_initially_in_one_height() {
    let s = first(1624, SPEED, RATE).unwrap();
    let i = s.first.i;
    assert_eq!(i, 14);
    let y = s.state.partner(i).unwrap();
    for (k, (a, b)) in s.state.0.iter().zip(&y.0).enumerate() {
        assert_eq!([a.x, a.a, a.b], [b.x, b.a, b.b]);
        assert_eq!(a.y != b.y, k == i - 1 || k == i);
    }
    let p = trace(s, SPEED, RATE, AFTER).pair.unwrap();
    let d = p.meet[1].unwrap();
    assert_eq!((d.i, d.a, d.b, d.t, p.quiet), (6, 1, -1, 706, Some(48)));
    let f = check(s, p, SPEED, RATE).unwrap();
    assert!(f.previous > 0.02 && f.after > 0.59 && f.bound > 0.17 && f.absent);
    let free = follow(s, SPEED, RATE, 0., 0, 8, |_| {});
    let off = follow(s, SPEED, RATE, 1., RATE / 4, 8, |_| {});
    assert!(off.bill < 0.);
    assert_eq!(
        (free.loose, free.collapse, off.collapse),
        (Some(28), Some(130), Some(131))
    );
}
#[test]
fn a_gap_bound_covers_both_closing_and_opening_during_a_drift() {
    let m = Motion::new(1., 64).unwrap();
    let mut line = Ring::straight();
    assert_eq!(gap(&m, &mut line, 8), 32.);
    line.0[0].x = -1.001;
    line.0[1].x = -1.001;
    line.0[2].x = 2.002;
    line.0[0].a = -1.;
    line.0[2].a = 1.;
    assert_eq!(line.places(), 1);
    assert!(gap(&m, &mut line, 1) < 0.);
    assert_eq!(line.places(), 0);
}
#[test]
fn two_velocities_are_sufficient_in_the_constructed_past() {
    let c = selected();
    assert_eq!(grid()[c.id], c);
    let w = middle::<N>(c, 8192, 1. / 4096., Launch::Both);
    for (i, (a, b)) in w[0].0.iter().zip(w[1].0).enumerate() {
        assert_eq!((a.x, a.y, a.a), (b.x, b.y, b.a));
        assert_eq!(a.b != b.b, i < 2);
    }
    let m = Motion::new(c.speed, RATE).unwrap();
    let r = Trial::calculate(c, w, RATE);
    assert!(r.paid && r.first && r.direct);
    for (j, mid) in w.iter().enumerate() {
        let t = Windows::of(r, j, RATE);
        let x = replay(&m, prior(&m, *mid, t.zero), t, |_, _| {});
        assert!(x.passed());
        assert!((x.gain - x.left - x.right).abs() < 1e-7);
        assert!(x.at_zero.difference(mid) < 1e-9);
        let (pressure, cost) = exchange(&m, x.at_zero, t);
        assert!(pressure > 3. && cost.abs() < 1e-12);
    }
    for k in [Launch::None, Launch::Light, Launch::Axial] {
        assert!(!trial(c, 8192, 1. / 4096., k, RATE).paid);
    }
}
#[test]
fn the_first_silence_and_the_designed_middle_give_different_work() {
    let c = selected();
    let mid = middle::<N>(c, 0, 0., Launch::Both);
    let r = Trial::calculate(c, mid, RATE);
    assert!(r.paid && r.future.gain[0] > 9.);
    let m = Motion::new(1., RATE).unwrap();
    let start = prior(&m, mid[0], WINDOW * RATE / READ);
    for j in 0..N {
        let q = read(start.rotated(j), |_, _, _, _| {});
        assert_eq!(q.first.unwrap().i, (5 + j) % N);
        assert_eq!(q.second.unwrap().i, (8 + j) % N);
        assert_eq!(q.quiet, Some(264));
        assert_eq!(q.result(), "work");
        assert!(q.gain < -2.8);
    }
}
