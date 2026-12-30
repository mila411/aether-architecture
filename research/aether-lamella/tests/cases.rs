#![forbid(unsafe_code)]
use aether_lamella::{
    bench::{Pair, Past},
    cases::{prepare, trial},
    Launch, MARK,
};
fn pair(case: &str, q: usize, mode: &str) -> Pair {
    let t = prepare(case, q, "mixed", mode).unwrap();
    let h = t.setup.bridge.length[0] * q;
    t.compare(Launch::prepare().unwrap(), |a, b| {
        if a.tick < 1704 * q + 1 + 2 * h {
            assert_eq!(a.s, b.s);
        }
        assert_eq!(b.r.permanent(), 0.);
        assert_eq!(b.p.echo.work, 0.);
    })
    .unwrap()
}

#[test]
fn two_signs_of_the_cost_on_the_same_receiver() {
    for (case, prevent) in [("firm", true), ("soft", false)] {
        let p = pair(case, 16, "normal");
        let v = &p.free.observed;
        assert_eq!((p.prevented(), p.induced()), (prevent, !prevent));
        assert!(v.preslip() && v.reserve > 0.);
        assert_eq!(
            (v.wave, v.front, v.reply, p.reaction),
            (27265, 27281, 27281, 27297)
        );
        assert!(p.reaction < v.receipt);
        assert_eq!(v.untouched(), !prevent);
        let swap = pair(case, 16, "swap");
        assert_eq!(swap.free.end[0], p.free.end[1]);
        assert_eq!(swap.free.receiver.permanent(), -p.free.receiver.permanent());
        assert_eq!((swap.prevented(), swap.induced()), (prevent, !prevent));
        let a = &p.free.observed.log[1];
        let b = &p.locked.observed.log[1];
        if prevent {
            assert!(a.later_peak < 0.999 * MARK && b.later_peak > 1.001 * MARK);
            assert_eq!(b.hand.again, 27587);
            assert_eq!(v.first_yield, 27578);
        } else {
            assert!(a.later_peak > 1.04 * MARK && b.later_peak < 0.98 * MARK);
            assert_eq!(a.hand.again, 27549);
            assert_eq!(v.first_yield, 0);
        }
    }
}

#[test]
fn the_reaction_does_not_require_a_permanent_impression() {
    for (case, prevent) in [("firm", true), ("soft", false)] {
        let elastic = pair(case, 16, "elastic");
        assert!(elastic.free.ledger.paid > 0.);
        assert_eq!(elastic.free.observed.receipt, 0);
        assert_eq!(elastic.free.receiver.permanent(), 0.);
        assert_eq!(
            (elastic.prevented(), elastic.induced()),
            (prevent, !prevent)
        );
    }
    let heavy = pair("firm", 16, "heavy");
    assert!(heavy.free.observed.preslip());
    assert!(!heavy.prevented());
    assert!(heavy.free.observed.split_return());
}

#[test]
fn a_later_peak_requires_an_earlier_memory() {
    let x = pair("firm", 8, "normal");
    assert!(x.locked.observed.log[1].later_peak > MARK);
    assert!(x.free.observed.log[1].later_peak < MARK);
    assert!(!x.prevented());
    assert!(pair("edge", 4, "normal").prevented());
    assert!(!pair("edge", 8, "normal").prevented());
}

#[test]
fn no_strike_or_no_port() {
    let l = Launch::prepare().unwrap();
    let mut t = trial("soft", 4).unwrap();
    t.past = Past::Still;
    let s = t
        .run(l, |a| {
            assert_eq!(a.r.y, 0.);
            assert_eq!(a.s[0].v, [0.; 4])
        })
        .unwrap();
    assert_eq!((s.ledger.start.energy, s.ledger.end.energy), (0., 0.));
    let b = pair("firm", 4, "bare");
    assert_eq!(b.reaction, 0);
    assert_eq!(b.free.ledger.paid, 0.);
    assert_eq!(b.free.ledger.end.arms, 0.);
    assert_eq!(b.free.end, b.locked.end);
    assert!(prepare("firm", 8, "guess", "normal").is_err());
    assert!(prepare("soft", 8, "mixed", "guess").is_err());
    assert!(trial("guess", 4).is_err());
    assert!(trial("k=NaN", 4).is_err());
    assert!(trial("k=-1", 4).is_err());
}

#[test]
fn one_parameter_is_sufficient_on_this_mesh() {
    let a = trial("k=0.1875", 16).unwrap();
    let mut b = trial("k=61", 16).unwrap();
    b.setup.surface.shear = a.setup.surface.shear;
    assert_eq!(a.setup, b.setup);
    let p = pair("k=0.1875", 16, "normal");
    assert!(p.induced() && p.free.observed.untouched());
    assert!(pair("k=61", 16, "normal").prevented());
}
