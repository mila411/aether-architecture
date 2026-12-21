use aether_wake::{lab::*, *};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-11 * (1. + a.abs() + b.abs()), "{a} {b}");
}
fn match_field(a: Pair, b: Pair) {
    close(a.0, b.0);
    close(a.1, b.1);
}

#[test]
fn only_two_components_per_site_even_after_restarting() {
    assert_eq!(
        std::mem::size_of::<Line>(),
        2 * N * std::mem::size_of::<f64>()
    );
    let mut w = signs(483);
    for _ in 0..13 {
        w.step(Law::default());
    }
    let mut copy = Ring(w.0);
    for _ in 0..128 {
        let a = w.step(Law::default());
        let b = copy.step(Law::default());
        assert_eq!(a.bonds, b.bonds);
        assert_eq!(a.leak, b.leak);
        assert_eq!(w, copy);
    }
    let removed = w.swap([ZERO; N]);
    close(power(&removed), copy.energy());
    for _ in 0..10 {
        assert_eq!(w.step(Law::default()).energy(), 0.);
    }
}

#[test]
fn all_exports_are_paid_and_one_contact_is_invertible_with_them() {
    for reverse in [false, true] {
        for out in [0., 0.04, 1.] {
            for leak in [0., 0.01, 1.] {
                let law = Law {
                    reverse,
                    out,
                    leak,
                    ..Law::default()
                };
                let mut w = Ring::<12>(std::array::from_fn(|i| {
                    Pair(i as f64 / 13., (i * i % 5) as f64 / 3.)
                }));
                let init = w.energy();
                let mut sent = 0.;
                for _ in 0..384 {
                    let original = w;
                    let f = w.step(law);
                    sent += f.energy();
                    close(init, sent + w.energy());
                    close(w.energy(), w.common() + w.contrast());
                    let mut copy = w;
                    copy.undo(law, &f);
                    for (a, b) in copy.0.into_iter().zip(original.0) {
                        match_field(a, b)
                    }
                }
            }
        }
    }
}

#[test]
fn no_stimulus_is_created_by_the_clock() {
    for mut w in [Line::still(), stripe(0.)] {
        let init = w.energy();
        for _ in 0..1024 {
            assert_eq!(w.step(Law::default()).energy(), 0.);
            close(w.energy(), init);
        }
    }
    let mut w = signs(0x555);
    for _ in 0..16 {
        close(w.common(), 0.);
        let prior = w.energy();
        close(
            w.step(Law::default()).energy(),
            prior * (1. - 0.96f64.powi(2)),
        );
    }
}

#[test]
fn fixed_rotations_cannot_spend_the_common_motion() {
    let law = Law {
        constant: 1.,
        ..Law::linear()
    };
    let mut a = single();
    let contrast = a.contrast();
    let mut sent = 0.;
    for _ in 0..2048 {
        sent += a.step(law).energy();
        close(contrast, sent + a.contrast());
        close(a.common(), 1.);
    }
}

#[test]
fn translating_by_one_also_translates_the_contact_order() {
    let law = Law::default();
    let mut a = signs(483);
    let mut b = a;
    b.0.rotate_right(1);
    for _ in 0..48 {
        let mut x = a.step(law);
        let y = b.step(Law {
            reverse: true,
            ..law
        });
        x.bonds.rotate_right(1);
        assert_eq!(x.bonds, y.bonds);
    }
}

#[test]
fn quiet_is_relative_to_the_perturbation() {
    let mut a = aged(Law::default());
    let mut b = a;
    b.0[0] = b.0[0].turn(1e-6);
    let start = b.energy();
    close(start, a.energy());
    for _ in 0..256 {
        a.step(Law::default());
        b.step(Law::default());
    }
    assert!(a.energy() > 0.999 * start);
    assert!(b.energy() < 0.1 * start);
}

#[test]
fn tangent_predicts_growth_inside_the_period_two_subspace() {
    let law = Law::default();
    let rho = tangent(law, 1.).2;
    let mut w = stripe::<12>(1e-9);
    let mut q = w.contrast();
    let mut r = 0.;
    for _ in 0..10 {
        w.step(law);
        r = (w.contrast() / q).sqrt();
        q = w.contrast();
    }
    assert!((r - rho).abs() < 1e-5);
    assert!(tangent(law, 0.218).2 < 1.);
}
