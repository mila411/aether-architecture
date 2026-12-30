#![forbid(unsafe_code)]
use aether_temper::{
    bench::{optical, poised, Log},
    Chamber, Result, B,
};

#[test]
fn the_entire_receiver_can_agree_past_both_returns_and_disagree_at_rest() -> Result<()> {
    let mut s = poised(optical()?, -8.);
    s.lengths = [192, 192];
    let mut near = Chamber::new(s, 4)?;
    s.lengths[1] = 576;
    let mut far = Chamber::new(s, 4)?;
    let mut prefix = Log::new(&near);
    for _ in 0..2 * near.delay()[1] {
        let u = near.advance()?;
        let v = far.advance()?;
        prefix.observe(&near, &u);
        assert_eq!(near.heads()[B], far.heads()[B]);
        assert_eq!(u.paid[B].work, v.paid[B].work);
        assert_eq!(u.incoming[1..3], v.incoming[1..3]);
    }
    let b = prefix.sites[B];
    assert!(b.hand.back.is_some() && b.offset.back.is_some());
    let a = near.advance()?;
    let b = far.advance()?;
    assert_eq!(a.incoming[1], b.incoming[1]);
    assert_ne!(a.incoming[2], b.incoming[2]);
    assert_ne!(near.heads()[B], far.heads()[B]);
    assert!(near.limit().unwrap()[B] > 1.);
    assert!(far.limit().unwrap()[B] < 1.);
    Ok(())
}
