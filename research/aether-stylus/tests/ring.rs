#![forbid(unsafe_code)]
use aether_stylus::{
    bench::MARK,
    ring::{run, Launch},
};

#[test]
fn two_views_on_one_ring_can_agree_as_the_hands_part() {
    let lamp = Launch::prepare().unwrap();
    let a = run(lamp, 3327, 4, "mixed", 320, |_, s| {
        let [x, y, _] = s.near;
        assert_eq!((x.gap(), x.y[2]), (y.gap(), y.y[2]));
    })
    .unwrap();
    let [p, q, _] = &a.logs;
    assert!(a.equal_displays() && a.fixed());
    assert_eq!((p.c.x.first, p.c.x.loss), (q.c.x.first, q.c.x.loss));
    assert_eq!((p.c.x.again, q.c.x.again), (0, 6877));
    assert!(p.c.end.y[0] > -0.9 * MARK && q.c.end.y[0] < -1.1 * MARK);
    let d = a.difference;
    assert_eq!(d.first[2], 6852);
    assert!(d.space > 0. && d.margin > 0. && d.peak[7] > 0.);
    assert!(d.last_motion[0] < d.after && d.last_contact[0] < d.after);
}
#[test]
fn equal_launches_remove_the_difference_and_sufficient_reversal_exposes_it() {
    let lamp = Launch::prepare().unwrap();
    let z = run(lamp, 3327, 4, "equal", 40, |_, _| {}).unwrap();
    assert_eq!(z.difference.count, [0; 9]);
    let b = run(lamp, 3327, 4, "opposite", 40, |_, _| {}).unwrap();
    assert!(!b.equal_displays());
    assert_eq!(b.difference.first[3], 0);
    assert!(b.difference.first[4] >= 6817);
}
