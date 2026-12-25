#![forbid(unsafe_code)]
use aether_crease::arms::*;
use aether_swell::{
    ellipse::{Arm as Start, Orbit},
    loop_line::Shape,
};
fn close(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() < t, "{a} vs {b}")
}
#[test]
fn fixed_limit_is_the_previous_instrument_after_its_common_delay() {
    let path = Pair::new(None, None).unwrap().observe(32, 32).unwrap();
    for (j, history) in [Shape::Single, Shape::Double].into_iter().enumerate() {
        let old = Orbit::new(history, TAP, EXTRA, Start::Empty).unwrap();
        for p in path.iter().take(50) {
            let y = old.at(p.time - SHORT).unwrap();
            close(p.travel[j], y.travel(), 2e-10);
            close(p.stored[j] / 4., y.contrast(), 1e-10);
        }
        close(path.last().unwrap().travel[j], old.lifetime_travel(), 3e-10);
    }
}
#[test]
fn equal_wear_can_reverse_a_reading_even_with_the_same_terminal_difference() {
    for (g, sign) in [(1., 1.), (2., 1.), (3., -1.), (4., -1.)] {
        let pair = Pair::new(Some(g), Some(g)).unwrap();
        let [a, b] = pair.ends();
        close(b - a, EXTRA, 1e-14);
        let path = pair.observe(16, 8).unwrap();
        let end = path.last().unwrap();
        assert!(end.travel[0] * sign > 0.04 && end.travel[1] > 2.5);
        assert!(path[0].lag < EXTRA);
        let mut lag = 0.;
        for p in path {
            assert!(p.lag >= lag - 1e-12 && p.lag <= EXTRA + 1e-12);
            lag = p.lag;
            assert!(p.heat >= 0.);
            close(p.residual(), 0., 2e-9)
        }
    }
}
#[test]
fn the_analytic_flight_obeys_the_same_local_pressure_law() {
    for g in [0.5, 2., 10.] {
        let a = Arm::new(SHORT, Some(g)).unwrap();
        let h = 1e-4;
        assert!(a.arrival(0.).unwrap().is_none());
        for t in [1.5, 3., 5., 10., 20., 30.] {
            let x = a.arrival(t).unwrap().unwrap();
            let prev = a.arrival(t - h).unwrap().unwrap();
            let next = a.arrival(t + h).unwrap().unwrap();
            let k = (next.launch - prev.launch) / (2. * h);
            let v = (1. - k) / (1. + k);
            let power = TAP * (-RATE * x.launch).exp();
            close(x.launch + x.delay, t, 3e-14);
            close(x.intensity, k * k * power, 1e-9);
            close(g * v, 2. * power * k, 1e-9);
            close(
                (next.heat - prev.heat) / (2. * h),
                g * v * v / (1. + v),
                1e-9,
            );
        }
    }
}
#[test]
fn two_different_arms_and_bad_inputs() {
    let pair = Pair::new(Some(4.), Some(2.)).unwrap();
    let a = *pair.observe(32, 1024).unwrap().last().unwrap();
    assert!(a.travel[0] < 0. && a.travel[1] < 0.);
    assert!(pair.observe(16, 0).is_err());
    assert!(Pair::new(Some(0.), None).is_err());
    assert!(Arm::new(-1., None).is_err());
}
