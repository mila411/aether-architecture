use aether_swell::enclosure::{prove, Region::*, SCALE};
#[test]
fn even_the_edges_of_the_box_assign_the_single_turn() {
    for which in [Nominal, Box, Heavy, Weak, Long] {
        let x = prove(which, 512).unwrap();
        println!("{which:?} {x:?}");
        assert!(x.locked_second.low > SCALE && x.locked_second.high < 2 * SCALE);
        if which == Heavy {
            assert!(x.first.high < SCALE)
        } else {
            assert!(x.first.low > SCALE && x.first.high < 2 * SCALE)
        }
        if matches!(which, Weak | Long) {
            assert!(x.second.low > SCALE && x.second.high < 2 * SCALE)
        } else {
            assert!(x.second.high < SCALE)
        }
        if matches!(which, Nominal | Box) {
            assert!(x.first_by_four.low > SCALE)
        }
    }
    assert!(prove(Box, 8192).is_err());
}
