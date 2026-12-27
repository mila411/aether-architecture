#![forbid(unsafe_code)]
use aether_chime::{
    bench::Bench,
    duet::{self, Catch, GAP},
    end::End,
    series::{Window, A, B},
    MARGIN,
};

#[test]
fn work_can_be_made_or_lost_by_the_reaction_after_the_first_stroke() {
    let setup = Bench {
        material: End::new(1. / 16., 1., 0.75),
        flight: 0.75,
        connected: true,
    };
    let mut first = None;
    for sign in [1., -1.] {
        for (screen, on, helped) in [
            (Window::All, false, false),
            (Window::All, true, true),
            (Window::Before, true, false),
            (Window::After, true, true),
            (Window::Early(3.125), true, true),
            (Window::Earned(3.125), true, true),
        ] {
            let p = [A, B, A.later(2.125), B.later(2.125).scaled(sign)];
            let x = Bench {
                connected: on,
                ..setup
            }
            .control(256, 12., &p, screen, |_, _, _| {})
            .unwrap();
            assert_eq!(
                x.cut.count(MARGIN),
                Some(if (sign == 1.) == helped { 2 } else { 1 })
            );
            assert_eq!(x.first_return, Some(3.25));
            assert!(x.crossings[0] < 3.125);
            assert_eq!(x.crossings[0], *first.get_or_insert(x.crossings[0]));
            if x.crossings.len() == 2 {
                assert!(x.crossings[1] < 3.125 + 3. * 0.75);
            }
        }
    }
}

#[test]
fn second_turn_on_one_of_two_fully_returning_lines() {
    for signs in ["++", "+-", "-+", "--"] {
        let mut ears = [Catch::default(); 2];
        let mut marks = vec![];
        let q = duet::drive(256, signs, GAP, 1., |h, pair| {
            for i in 0..2 {
                if ears[i].hear(h, pair[i])? {
                    marks.push(i);
                }
            }
            Ok(())
        })
        .unwrap();
        let expected = usize::from(signs.as_bytes()[0] != signs.as_bytes()[1]);
        assert_eq!(marks, vec![expected]);
        for i in 0..2 {
            assert_eq!(q[i].count(MARGIN), Some(if i == expected { 2 } else { 1 }));
            assert!((q[i].book.input - 1.).abs() < 1e-12);
            assert_eq!(ears[i].work(), q[i].load.removed());
        }
    }
}
#[test]
fn outside_the_alphabet_both_catches_can_fire_or_wait() {
    // Work through the cut. Silence alone cannot certify an absent future turn.
    for (signs, gap, gain, want) in [
        ("++", GAP, 0.25, [false, false]),
        ("++", GAP, 0.5, [true, false]),
        ("+-", GAP, 0.5, [false, true]),
        ("++", GAP, 1.5, [true, false]),
        ("+-", 1.5, 1., [true, false]),
        ("+-", 2.5, 1., [true, true]),
        ("++", 3., 1., [false, false]),
    ] {
        let mut ears = [Catch::default(); 2];
        let mut seen = [false; 2];
        duet::drive(256, signs, gap, gain, |h, pair| {
            for i in 0..2 {
                if ears[i].hear(h, pair[i])? {
                    assert!(!seen[i]);
                    seen[i] = true;
                }
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(seen, want, "{signs} {gap} {gain}");
    }
    assert!(duet::pair("AA", GAP, 1.).is_err());
    assert!(duet::drive(256, "+-", 1.7, 1., |_, _| Ok(())).is_err());
}
