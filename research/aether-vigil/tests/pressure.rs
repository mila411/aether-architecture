use aether_vigil::{lab::*, *};

#[test]
fn a_late_arm_can_contradict_a_paid_early_arm() {
    let (r, _, m) = run(
        Witness::default(),
        |t| packet(t, 23, 16, H, V),
        END,
        |_, _, _, _, _| {},
    );
    assert_eq!(
        (r.first, r.last, r.runs, r.positive, r.negative),
        (39, 60, 2, 8, 12)
    );
    // In further darkness even a perfect tap could not open the shutter.
    assert!(m.energy() < FLOOR);
}

#[test]
fn weak_crossing_radiates_more_than_the_whole_second_front() {
    let q = 1. / 16.;
    let measure = |a, b| {
        let mut post = 0.;
        let (r, _, m) = run(
            Witness::default(),
            |t| packet(t, 1, 4, a, b),
            END,
            |t, _, o, _, _| {
                if t > 5 {
                    post += o.report.energy();
                }
            },
        );
        assert!(m.energy() < FLOOR);
        (r.first, post)
    };
    let x = H * 4.;
    let y = V * q;
    let (first, post) = measure(x, y);
    assert_eq!(first, 7);
    assert!(post > q * q);
    assert_eq!(measure(x, DARK), (0, 0.));
    assert_eq!(measure(DARK, y), (0, 0.));
}

#[test]
fn rotating_both_axes_preserves_arm_power_but_does_not_preserve_order_labels() {
    // H, -V becomes V, H under a proper quarter rotation of the two axes.
    for gap in 1..=96 {
        let mut a = Witness::default();
        let mut b = Witness::default();
        let mut c = Witness::default();
        for t in 1..=END {
            let i = packet(t, 1, gap, H, -V);
            let x = a.contact(i);
            let y = b.contact(packet(t, 1, gap, V, H));
            let z = c.contact(i.turn(0.333));
            assert_eq!(x.arm(), y.arm());
            assert_eq!(x.arm(), z.arm());
            assert!((x.report.energy() - z.report.energy()).abs() < 1e-13);
            assert_eq!(x.report.energy(), y.report.energy());
        }
    }
}

#[test]
fn silence_does_not_supply_a_boundary_and_the_model_needs_no_prelude() {
    for gap in 0..=96 {
        let mut a = Witness::default();
        let mut b = Witness::default();
        for _ in 0..81 {
            b.contact(DARK);
        }
        for t in 1..=END {
            let i = packet(t, 1, gap, H, V);
            assert_eq!(a.contact(i), b.contact(i));
        }
        assert!(a.motion.energy() < FLOOR);
    }
}
