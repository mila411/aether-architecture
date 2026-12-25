#![forbid(unsafe_code)]
use aether_riffle::four::Ratio;
use aether_riffle::hand::{predecessors, Hand, Pool};
#[test]
fn old_and_first_light_have_the_same_infinite_movie() {
    let d = Pool::DARK;
    let a = Pool::RETURN;
    assert_eq!(d.step(Hand::Right), Ok(a));
    for p in [a, Pool::OTHER, Pool::OTHER.inverted()] {
        assert_eq!(p.step(Hand::Right), Ok(d));
    }
    assert_eq!(d.step(Hand::Left), Ok(a.inverted()));
    assert_eq!(d.step(Hand::Still), Ok(d));
    assert_eq!(d.optical(), 0.);
    assert_eq!(a.optical(), 1.);
}
#[test]
fn the_prior_cannot_be_read_in_the_drawing() {
    for (b, expected) in [
        (0, Ratio(1, 2)),
        (1, Ratio(9, 26)),
        (2, Ratio(50, 181)),
        (3, Ratio(245, 1042)),
        (4, Ratio(7938, 38251)),
    ] {
        let d = Pool::DARK.background(b).unwrap();
        let back = predecessors(d).unwrap();
        let shape = d.step(Hand::Right).unwrap();
        assert_eq!(shape, Pool::RETURN.background(b).unwrap());
        assert_eq!(shape.light(), Pool::RETURN.light());
        assert_eq!(back.len(), usize::from(4 * b + 3));
        let mut r = 0;
        let mut m = 0;
        for (s, w) in back {
            if s == shape {
                r += w
            }
            m += w;
            assert_eq!(d.counts(), s.counts());
            assert_eq!(
                s.step(Hand::Left).unwrap(),
                s.inverted().step(Hand::Right).unwrap().inverted()
            );
        }
        assert_eq!(Ratio::new(r, m), expected);
    }
}
#[test]
fn the_bound_pair_breaks_the_repeat() {
    let d = Pool::DARK;
    let before = Pool::OTHER;
    assert_eq!(before.bind().0, before);
    assert_eq!(before.step(Hand::Right), Ok(d));
    assert_eq!(d.bind().0, d);
    let (spent, paid) = d.step(Hand::Right).unwrap().bind();
    assert_eq!(paid, [true, false, false]);
    assert_eq!(spent.counts(), [1, 1]);
    let left = spent.step(Hand::Right).unwrap();
    assert_eq!(left.light(), [1, -1, 0]);
    assert_eq!(left.bind().0, left);
    assert_eq!(left.step(Hand::Right), Ok(left));
}
