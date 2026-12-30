#![forbid(unsafe_code)]
use aether_temper::{bench::optical, cases::get, pulse::compare, Chamber, Result, A, B, C};

#[test]
fn both_worlds_are_already_unloading_before_the_intervention() -> Result<()> {
    let q = 4;
    let t = get("unwind", optical()?)?;
    let mut w = Chamber::new(t.setup, q)?;
    assert_eq!(w.total().invariant, 0.);
    assert_eq!(w.total().lines, 0.);
    assert!(w
        .heads()
        .iter()
        .all(|x| x.y == 0. && x.e == 0. && x.heat() == 0.));
    let mut earlier = w.heads();
    for _ in 0..q * t.cut {
        earlier = w.heads();
        w.advance()?;
    }
    let x = w.heads()[A];
    assert!(x.offset() > 1. && x.offset() < earlier[A].offset() && x.e < 0.);
    assert!(w.heads()[B].y.abs() < 1. && w.heads()[B].offset().abs() < 1.);
    let mut copy = w.arrest_a();
    assert_eq!(w.heads(), copy.heads());
    assert_eq!(w.total().mechanical, copy.total().mechanical);
    let delay = w.delay()[0];
    let mut descending = true;
    for i in q * t.cut + 1..=q * 64 * t.time {
        let a = w.advance()?;
        let b = copy.advance()?;
        assert_eq!(a.incoming[2], b.incoming[2]);
        assert_eq!(w.heads()[C], copy.heads()[C]);
        if i <= q * t.cut + delay {
            assert_eq!(w.heads()[B], copy.heads()[B])
        }
        if i == q * t.cut + delay + 1 {
            assert_ne!(a.incoming[1], b.incoming[1]);
        }
        if w.heads()[A].offset() >= 1. && descending {
            assert!(a.paid[A].creep < 0.);
        } else {
            descending = false
        }
    }
    assert!(!descending);
    Ok(())
}
#[test]
fn a_later_opposite_entry_is_no_return() -> Result<()> {
    let c = get("unwind", optical()?)?;
    for q in [2, 4] {
        let early = compare(c.setup, q, c.cut * q, 64 * q * c.time)?;
        assert_eq!(early.verdict(), 1);
        let a = early.live.sites[A];
        let b = early.live.sites[B];
        assert!(a.first_slide.is_none() && a.offset.lost.unwrap() < b.hand.back.unwrap());
        assert_eq!(b.hand.sign, -1);
        assert_eq!(b.offset.sign, -1);
        assert!(b.offset.opposite.is_none());
        assert_eq!(early.held.sites[B].offset.entries, 1);
        assert!(early.held.sites[A].first_slide.is_none());
        let after = compare(c.setup, q, a.offset.lost.unwrap(), 64 * q * c.time)?;
        assert!(after.first_change.unwrap() > b.hand.back.unwrap().max(b.offset.back.unwrap()));
        assert_eq!(after.held.sites[B].hand.back, b.hand.back);
        assert_eq!(after.held.sites[B].offset.back, b.offset.back);
        assert!(
            early.held.sites[A].offset.lost.is_none() && early.held.sites[B].offset.back.is_none()
        );
        let late = compare(c.setup, q, c.cut * q, 64 * q * 96)?;
        assert!(late.held.sites[B].hand.back.is_none());
        assert!(late.held.sites[B].hand.opposite.is_some());
        assert_eq!(late.verdict(), 0);
    }
    Ok(())
}
