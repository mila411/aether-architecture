#![forbid(unsafe_code)]
use aether_shuttle::{
    bridge::Feed,
    shuttle::{rig, FEE, STROKE, TURN},
    Pair,
};

#[test]
fn the_pickup_recovers_all_the_input_on_both_sides_of_a_front() {
    let mut b = rig(0.25, STROKE, FEE).unwrap();
    b.origins = Pair(0.37, 0.61);
    let feed = Feed::oblique(TURN).unwrap();
    let plain = b.run(&feed, 64, 8., false, |_| {}).unwrap();
    for reverse in [false, true] {
        let mut energy = [0.; 2];
        let mut edge = [0.; 2];
        let mut pieces = [0; 2];
        let r = b
            .run_resolved(
                &feed,
                64,
                8.,
                reverse,
                |_| {},
                |side, t, dt, power| {
                    let i = side as usize;
                    assert!((edge[i] - t).abs() < 1e-12 && dt > 0. && power >= 0.);
                    edge[i] = t + dt;
                    pieces[i] += 1;
                    energy[i] += power * dt;
                },
            )
            .unwrap();
        assert_eq!(plain.end, r.end);
        for (i, shaft) in [r.end.left.shaft, r.end.right.shaft].iter().enumerate() {
            assert_eq!(edge[i], 8.);
            assert!(pieces[i] > 8 * 64 && shaft.sent > 0.);
            assert!((shaft.work + shaft.sent - energy[i]).abs() < 1e-13);
        }
    }
}
