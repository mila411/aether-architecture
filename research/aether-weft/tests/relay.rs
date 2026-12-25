use aether_weft::relay::{orders, Mail};

#[test]
fn no_delivery_order_supplies_a_second_sign_or_an_infinite_wait() {
    for (n, states) in [(3, 51), (4, 263), (5, 1295), (6, 6175)] {
        let x = orders(&format!("ah{}", "q".repeat(n - 2))).unwrap();
        assert_eq!(x.states, states);
        assert_eq!((x.terminals, x.repeats), (0, 0));
        assert_eq!(x.max_gap, Some(6 * n - 8));
        let y = orders(&format!("ah{}h", "q".repeat(n - 3))).unwrap();
        assert_eq!(y.terminals, 1);
        assert_eq!(y.max_gap, None);
    }
    assert!(orders("ahqqqqq").is_err());
}
#[test]
fn lose_the_front_and_the_other_packet_fills_the_eye() {
    let mut m = Mail::start("ahqqqqq").unwrap();
    assert_eq!(m.pending().len(), 2);
    let e = m.energy2();
    assert_eq!(m.lose(1).unwrap().0, 6);
    assert_eq!(m.energy2() + 1, e);
    assert_eq!(m.deliver(0).unwrap().capture, -1);
    assert!(m.pending().is_empty());
    assert!(m.deliver(0).is_err());
}
