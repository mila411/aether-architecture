use aether_vigil::*;

#[test]
fn every_arm_and_loss_is_paid_for_even_in_darkness() {
    let mut w = Witness::default();
    let mut balance = 0.;
    let mut seed = 112333u32;
    let mut number = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f64 / u32::MAX as f64 - 0.5
    };
    for j in 0..900 {
        let beam = if j % 7 == 0 {
            Ray::from_components(std::array::from_fn(|_| number()))
        } else {
            DARK
        };
        let out = w.contact(beam);
        let p = out.tap.circular();
        let Ray(Pair(a, b), Pair(c, d)) = out.tap;
        assert!((p.pressure() - 2. * (b * c - a * d)).abs() < 1e-12);
        assert_eq!(out.report.0.power() * out.report.1.power(), 0.);
        assert!((out.report.energy() - (p.pressure().abs() - FLOOR).max(0.)).abs() < 1e-12);
        assert!((out.tap.energy() - out.report.energy() - out.dump.energy()).abs() < 1e-12);
        balance += beam.energy() - out.light();
        assert!((balance - w.motion.energy()).abs() < 1e-10);
    }
}

#[test]
fn no_schedule_or_secret_clock_can_survive_loss_of_motion() {
    let mut a = Witness::default();
    for _ in 0..471 {
        assert_eq!(a.contact(DARK).light(), 0.);
    }
    assert_eq!(a.motion, Motion::default());
    a.contact(H);
    for _ in 0..7 {
        a.contact(DARK);
    }
    a.contact(V);
    let mut b = Witness {
        motion: a.motion,
        ..Witness::default()
    };
    for _ in 0..300 {
        assert_eq!(a.contact(DARK), b.contact(DARK));
        assert_eq!(a.motion, b.motion);
    }
}

#[test]
fn coplanar_excitations_cannot_fool_the_pressure_difference() {
    for axis in [H, V, (H + V) * 0.5] {
        let mut w = Witness::default();
        for j in 0..400 {
            let pulse = if j % 23 == 0 {
                axis.turn(j as f64 / 100.)
            } else {
                DARK
            };
            assert_eq!(w.contact(pulse).report, DARK);
        }
    }
}
