#![forbid(unsafe_code)]
use aether_chime::{
    bench::Bench,
    end::End,
    series::{Pulse, A, B},
    MARGIN,
};
use aether_yoke::order::{self, Source};
fn bench(end: End, connected: bool) -> Bench {
    Bench {
        material: end,
        flight: 0.25,
        connected,
    }
}
#[test]
fn matched_limit_recovers_yokes_whole_line() {
    for (name, pulses) in [
        ("AB", vec![A, B]),
        ("BA", vec![B.later(-0.75), A.later(0.75)]),
        (
            "single",
            vec![Pulse {
                at: 1.,
                wave: [1., 0.],
            }],
        ),
    ] {
        let mut y = vec![];
        let reference = order::run(Source::Named(name), 256, |_, v| y.push(v)).unwrap();
        let mut c = vec![];
        let x = bench(End::MATCHED, true)
            .run(256, 4., &pulses, |_, _, s| c.push(s.arriving))
            .unwrap();
        assert_eq!(y.len(), c.len());
        for (a, b) in y.into_iter().zip(c) {
            assert!((a - b).abs() < 1e-12);
        }
        assert!((x.cut.load.removed() - reference.last.delivered.energy).abs() < 1e-12);
        assert!((x.cut.book.signed - reference.last.delivered.position).abs() < 1e-12);
        assert_eq!(x.crossings.is_empty(), reference.paid_at.is_none());
        assert!(x.first_return.is_none());
    }
}
#[test]
fn rerouting_the_answer_cannot_be_known_before_the_flight() {
    let run = |on| {
        let mut file = vec![];
        let x = bench(End::new(0.125, 4., 0.5), on)
            .run(256, 6., &[A, B], |_, _, s| file.push(s.sent.to_bits()))
            .unwrap();
        (x, file)
    };
    let (on, one) = run(true);
    let (off, two) = run(false);
    assert!(off.cut.book.diverted > 0. && on.cut.book.diverted == 0.);
    assert_eq!(on.first_return.unwrap() - on.first_answer.unwrap(), 0.25);
    let k = one.iter().zip(&two).take_while(|(x, y)| x == y).count();
    assert_eq!(k as f64 / 256., on.first_return.unwrap());
    assert!((on.cut.load.removed() - off.cut.load.removed()).abs() > 1e-5);
}
#[test]
fn trapped_or_lossless_ends_do_no_work() {
    for m in [End::Fixed, End::new(0.125, 1., 0.)] {
        let x = bench(m, true).run(128, 6., &[A, B], |_, _, _| {}).unwrap();
        assert_eq!(x.cut.load.removed(), 0.);
        assert!(x.cut.book.returns > 0. && x.cut.residual().abs() < 1e-11);
        assert!(x.crossings.is_empty());
    }
    let silent = bench(End::new(0.125, 1., 1.), true)
        .run(128, 4., &[B], |_, _, _| {})
        .unwrap();
    assert_eq!(silent.cut.count(MARGIN), Some(0));
}
