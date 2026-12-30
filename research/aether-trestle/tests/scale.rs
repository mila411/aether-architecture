#![forbid(unsafe_code)]
use aether_trestle::{
    bench::{sign, MARK},
    scale::{Charge, Scales},
};

#[test]
fn same_gap_even_though_different_springs_forgot() {
    for charge in [Charge::Empty, Charge::Loaded] {
        for q in [2, 4, 16, 64] {
            let mut w = Scales::new(charge, 1., 64 * q).unwrap();
            let initial = w.state[0].y;
            assert_eq!(w.paid[0], w.paid[1]);
            assert!(w.state.iter().all(|s| w.mount.momentum(*s) == 0.));
            let mut marked = false;
            for _ in 0..5 * 64 * q {
                w.advance().unwrap();
                let [a, b] = w.state;
                assert_eq!(a.gap(), b.gap());
                assert_eq!(a.v[0] - a.v[1], b.v[0] - b.v[1]);
                assert_eq!(a.y[1], initial[1]);
                assert_eq!(b.y[0], initial[0]);
                assert_eq!(w.dry[0], w.dry[1]);
                assert_eq!(w.numerical[0], w.numerical[1]);
                marked |= a.gap() >= MARK
            }
            assert!(w.held() && marked);
            let [a, b] = w.state;
            assert!(a.gap().abs() < MARK && a.y[0].abs() < MARK);
            if matches!(charge, Charge::Loaded) {
                assert!(b.y[0] >= MARK)
            }
        }
    }
}
#[test]
fn break_symmetry_without_changing_the_initial_positions() {
    for charge in [Charge::Empty, Charge::Loaded] {
        let mut w = Scales::new(charge, 1.05, 256).unwrap();
        assert_eq!(w.initial[0].y, w.initial[1].y);
        let mut different = 0;
        for _ in 0..1280 {
            w.advance().unwrap();
            let [a, b] = w.state;
            different += usize::from(sign(a.gap()) != sign(b.gap()))
        }
        assert!(different > 0)
    }
}
