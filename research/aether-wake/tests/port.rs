use aether_wake::{lab::*, opposite::*, *};

#[test]
fn a_dark_source_cannot_report_a_first_ray_even_at_zero_threshold() {
    let (d, light, remaining, err) = observe(Line::still(), tapped(), false);
    assert_eq!(
        (d.first, d.peak, d.total, remaining, err),
        (0, 0., 0., 0., 0.)
    );
    assert_eq!(light, [ZERO; WINDOW]);
}

#[test]
fn symmetry_does_not_reduce_to_counting_boundaries() {
    let (a, b) = (0b000001011111, 0b000001101111);
    assert_eq!(boundaries(a), boundaries(b));
    assert_eq!(signs(a).adjacent(), signs(b).adjacent());
    assert_eq!((trial(a).first, trial(b).first), (0, 3));
}

#[test]
fn translation_or_reflection_closes_the_common_port() {
    let mut counts = [0; 4];
    for m in balanced() {
        let (a, b) = opposite::<N>(u32::from(m));
        let i = usize::from(a) * 2 + usize::from(b);
        counts[i] += 1;
        let d = trial(m);
        assert_eq!(d.first == 0, a || b);
        assert!(d.first <= 6);
    }
    assert_eq!(counts, [552, 308, 24, 40]);
}

#[test]
fn one_delayed_path_can_make_an_absent_signal_appear() {
    let law = tapped();
    let w = signs(63);
    let (left, _, _, _) = observe(w, law, false);
    let (right, _, _, _) = observe(w, law, true);
    assert_eq!((left.first, right.first), (0, 1));
}

#[test]
fn a_linear_uniform_measurement_has_no_answer() {
    let law = Law {
        twist: 0.,
        ..tapped()
    };
    let (meter, _, _, _) = observe(signs(483), law, false);
    assert!(meter.total < 1e-25);
    assert!(trial(483).total > 0.01);
}
