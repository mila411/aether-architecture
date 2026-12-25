use aether_swell::rack::{
    Audit,
    Beam::{self, *},
    Rack::{self, *},
    Track,
};
fn track(beam: Beam, rack: Rack, separation: f64, n: usize) -> Audit {
    Track::new(beam, rack, 0.3, 0.54, separation)
        .unwrap()
        .run(24., n, |_, _| {})
        .unwrap()
}
#[test]
fn two_adequate_illuminations_can_move_one_pitch_but_fail_to_move_two() {
    let go = |beam, rack| track(beam, rack, 1.5, 9600);
    let y = go(Sum, Teeth);
    let x = go(Sum, Gap);
    let u = go(Early, Teeth);
    let v = go(Late, Teeth);
    let e = go(RootSumSquares, Teeth);
    for run in [u, v, y, x, e, track(Sum, Teeth, 6., 9600)] {
        println!("{run:?}")
    }
    assert!(u.last.travel > 1. && v.last.travel > 1.);
    assert!(y.first.unwrap() < 5.5 && y.last.travel + y.rest < 1.85);
    assert!(x.second.is_some() && x.last.travel > 2.4);
    assert!((e.last.input - u.last.input - v.last.input).abs() < 1e-12);
    assert!(e.last.travel + e.rest < 2.);
    assert!(track(Sum, Teeth, 6., 9600).second.is_some());
}
#[test]
fn refine_across_the_gap_and_compare_with_a_linear_first_integral() {
    for rack in [Teeth, Gap, Linear, Uniform, Free] {
        let go = |n| track(Sum, rack, 1.5, n);
        let a = go(4800);
        let b = go(9600);
        let c = go(19200);
        let diff = |x: Audit, y: Audit| (x.last.travel - y.last.travel).abs();
        assert!(
            diff(a, b) < 2e-6 && diff(b, c) < 2e-7,
            "{rack:?} {} {}",
            diff(a, b),
            diff(b, c)
        );
        assert!(c.error < 2e-8, "{rack:?} {}", c.error);
        assert!(c.rest < 1e-12);
        if matches!(rack, Linear | Free) {
            let tau = std::f64::consts::TAU;
            let q = c.last.travel;
            let impulse = 1.08 * (2. + 4.0_f64.tanh() + 5.5_f64.tanh());
            let drag = if rack == Linear {
                q - (tau * q).sin() / tau
            } else {
                0.
            };
            assert!((q + drag - impulse).abs() < 1e-10);
        }
    }
    assert!(Track::standard(Sum, Teeth)
        .run(10., 100, |_, _| {})
        .is_err());
}
