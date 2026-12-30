#![forbid(unsafe_code)]
use aether_stylus::{
    bench::MARK,
    relay::{assembly, compare},
    wire::{even, Wire},
};

#[test]
fn common_gap_can_launch_opposite_waves() {
    let (f, l) = assembly("short").unwrap();
    for q in [2, 4, 8] {
        let report = compare(f, l, q, 16, |_, _, _| {}).unwrap();
        assert!(
            report.errors.iter().all(|x| *x < 1e-15),
            "{:?}",
            report.errors
        );
        for (k, r) in report.sides.iter().enumerate() {
            let a = if k == 0 { -1. } else { 1. };
            assert!(r.last * a > 1.05 * MARK && r.near.end.y[2] * a > 1.1 * MARK);
            assert_eq!(r.far.entries, 1);
            assert!(r.near.g.loss > 0 && r.near.first > r.near.g.loss);
            assert_eq!(r.dates[1], r.dates[0] + l.length * q);
            assert_eq!(r.dates[3], r.dates[2] + l.length * q);
            assert!(r.dates[0] < r.near.d.first && r.fixed());
            assert_eq!(r.energy[1], 0.);
            assert!(r.loss[2] > 0. && r.energy[2] > 0. && r.near.flux < 0.);
            assert!(r.residual.abs() < 1e-10 * MARK * MARK)
        }
    }
}
#[test]
fn inertia_alone_sends_a_wave_but_cannot_move_this_load() {
    for name in ["no_jaw", "no_line", "still"] {
        let (f, l) = assembly(name).unwrap();
        let trial = compare(f, l, 4, 12, |_, _, _| {}).unwrap();
        for x in trial.sides {
            assert_eq!((x.far.peak(), x.moved), (0., 0));
            if name == "no_jaw" {
                assert_eq!(x.dates, [235, 363, 0, 0]);
                assert!(x.loss[2] > 0. && x.near.flux < 0.);
            } else {
                assert_eq!(x.dates, [0; 4])
            }
        }
    }
}
#[test]
fn rigid_reflection_and_coated_ends_have_the_same_causal_prefix() {
    let (f, l) = assembly("short").unwrap();
    let mut a = Wire::new(f, 0, l, 4).unwrap();
    let mut b = Wire::new(f, 0, assembly("rigid").unwrap().1, 4).unwrap();
    let mut first = 0;
    let mut departure = 0;
    for i in 1..=4096 {
        let r = a.advance().unwrap();
        let s = b.advance().unwrap();
        assert_eq!(s.slip, 0.);
        if r.sent[0] != 0. && first == 0 {
            first = i
        }
        if a.near() != b.near() && departure == 0 {
            departure = i
        }
    }
    assert_eq!(departure, first + 2 * l.length * 4);
    assert!(Wire::new(even(), 2, l, 4).is_err())
}
