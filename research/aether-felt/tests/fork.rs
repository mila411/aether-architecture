#![forbid(unsafe_code)]
use aether_felt::bench::{standard, MARK};
use aether_felt::source::fresh;
use aether_witness::bench::History;

#[test]
fn a_second_mark_is_no_receipt_for_the_first_ones_loss() {
    let v = fresh(History::Bare).unwrap().0.speed;

    let trial = |name| standard("fork", name, 4, v).unwrap();
    let (mut a, mut b) = (trial("main").make().unwrap(), trial("both").make().unwrap());
    let mut first = 0;
    let mut distinct = 0;
    for j in 1..=13312 {
        a.step().unwrap();
        b.step().unwrap();
        let c = a.sites()[2];
        let d = b.sites()[2];
        if c != d && distinct == 0 {
            distinct = j
        }
        if c.x[0] >= MARK && first == 0 {
            first = j
        }
        assert_eq!(c.x[0] >= MARK, d.x[0] >= MARK);
        assert_eq!(c.x[0] <= -MARK, d.x[0] <= -MARK);
    }
    assert_eq!((first, distinct), (2838, 3009));
    assert!(a.fixed() && b.fixed());
    assert!(a.sites()[1].x[0] > MARK && b.sites()[1].x[0].abs() < MARK);
    assert!(a.sites()[2].x[0] > MARK && b.sites()[2].x[0] > MARK);
    assert_ne!(a.sites()[2], b.sites()[2]);
    let t = trial("tail").run().unwrap();
    assert!(t.marks.iter().all(|m| m.active == 0));
}
