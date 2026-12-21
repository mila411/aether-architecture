use aether_wake::{
    history::{order::*, *},
    *,
};

fn next(mut ring: Line, law: Law) -> Option<usize> {
    let threshold = Worker::new().motion.energy() * 0.001;
    (1..=128).find(|_| ring.step(law).energy() >= threshold)
}

#[test]
fn an_offer_can_hide_a_memory_on_the_same_trajectory() {
    let (_, gate) = guide::reference();
    let (w, _) = transmit(Order::Early, 16, Setup::default());
    let expected = [(0, 22, 68), (7, 16, 32), (16, 15, 36)];
    for (delay, first, grants) in expected {
        let r = joint(w, delay, gate);
        assert_eq!((r.first, r.grants, r.through128), (first, grants, grants));
        assert_eq!(r.peak16 >= gate, first <= 16);
        assert!((r.attempts + r.bonds + r.left - w.energy()).abs() < 1e-10);
    }
}

#[test]
fn the_second_receipt_leaves_no_packet_to_read() {
    let setup = Setup::default();
    let mut grants = vec![];
    for (order, first) in [(Order::Early, 15), (Order::Late, 26)] {
        let (line, past) = transmit(order, 16, setup);
        assert_eq!(past.incident, 2. * BEAM);
        assert_eq!(past.detector, past.incident / 4.);
        assert_eq!(past.first, 0);
        assert!(past.error < 1e-10);
        let isolated = Ring(line.0);
        assert_eq!(next(isolated, setup.law), Some(first));
        grants.push(service(isolated, setup.law));
    }
    assert_eq!(grants, [68, 96]);
}

#[test]
fn the_order_discriminator_needs_a_promise_and_a_preparation() {
    let setup = Setup::default();
    for (order, wake) in [
        (Order::Early, true),
        (Order::Late, false),
        (Order::Even, false),
        (Order::Uneven, true),
    ] {
        let (line, _) = transmit(order, 24, setup);
        assert_eq!(next(line, setup.law).is_some_and(|n| n <= 16), wake);
        for control in [
            Setup {
                cold: true,
                ..setup
            },
            Setup {
                law: Law::linear(),
                ..setup
            },
        ] {
            let (line, _) = transmit(order, 24, control);
            assert_eq!(next(line, control.law), None);
        }
    }
    let (earlier, past) = transmit(Order::Early, 8, setup);
    assert_eq!(past.incident, 2. * BEAM);
    assert!(next(earlier, setup.law).unwrap() > 16);
    assert_ne!(transmit(Order::Early, 40, setup).1.first, 0);
}
