use aether_swell::{
    crossing::{power, Crossing as C, Load, Passage},
    source::{first, second, Ray},
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-12, "{a} {b}");
}

#[test]
fn incident_motion_is_autonomous_and_can_be_split_at_any_place() {
    for ray in [first(), second(), Ray::new([2., -3., 1.], 1.4).unwrap()] {
        for d in [0., 0.01, 0.9, 2.4, 5.5, 10.] {
            let x = ray.travel(d).unwrap();
            close(ray.radiated(d).unwrap() + x.stored(), ray.stored());
            close(
                x.travel(1.).unwrap().amplitude(),
                ray.travel(1. + d).unwrap().amplitude(),
            );
        }
    }
    assert!(Ray::new([f64::NAN; 3], 0.4).is_err());
    assert!(second().travel(-1.).is_err());
}
#[test]
fn energy_is_counted_on_both_sides_and_in_flight() {
    for (k, d, p, s) in [
        (0., 0., 1., 1.),
        (0.5, 3., 0.8, 0.5),
        (1., 12., -1., 0.3),
        (0.25, 3., -0.8, 0.6),
    ] {
        let line = C::new(k, d, p, s).unwrap();
        for j in 0..=320 {
            let t = f64::from(j) / 8.;
            let m = line.at(t).unwrap();
            let sum = line.balance(t).unwrap();
            close(
                m.a * m.a,
                m.through * m.through
                    + m.reflected * m.reflected
                    + m.drive_a.powi(2)
                    + 2. * k * m.stored_motion * (m.a - m.stored_motion),
            );
            close(
                m.b * m.b + m.arrived.powi(2),
                power(m.drive_b) + power(m.other),
            );
            close(sum.total(), C::initial_energy());
            assert!(sum.travelling >= -1e-13 && sum.held >= 0.);
            if t <= d {
                assert_eq!(m.arrived, 0.)
            }
        }
        close(line.lifetime().total(), C::initial_energy());
    }
    assert!(C::new(0.2, -0.1, 0., 0.5).is_err());
    assert!(C::standard().on_path(3., 4.).is_err());
}
#[test]
fn partial_motion_never_finishes_and_a_late_return_cannot_undo_a_turn() {
    let c = C::standard();
    let bare = C::new(0., 3., 0.8, 0.5).unwrap();
    let late = C::new(0.5, 8., 0.8, 0.5).unwrap();
    let pass = |x: C, l| match x.passage(l, 1.).unwrap() {
        Passage::Reached(t) => t,
        _ => panic!("no passage"),
    };
    let ta = pass(c, Load::First);
    let tb = pass(bare, Load::Second);
    println!(
        "first {ta:.12} bare second {tb:.12} at return {:.12} ceiling {:.12}",
        c.balance(3.).unwrap().b,
        c.lifetime().b
    );
    assert!(ta < 3. && tb > 4.5 && tb < 8.);
    close(pass(late, Load::Second), tb);
    close(c.balance(3.).unwrap().b, bare.balance(3.).unwrap().b);
    close(c.lifetime().b, 0.880040382390865);
    assert!(c.balance(3.).unwrap().b > 0.22);
    assert_eq!(c.passage(Load::Second, 1.).unwrap(), Passage::Short);
    assert_eq!(c.passage(Load::First, 1.5).unwrap(), Passage::Boundary);
    assert!(C::new(0.5, 3., 0., 0.5).unwrap().lifetime().b > 1.);
    assert!(C::new(0.5, 3., -0.8, 0.5).unwrap().lifetime().b > 2.);
}

#[test]
fn extending_the_path_can_lose_and_restore_a_completion() {
    let second = |d| C::new(0.5, d, 0.8, 0.5).unwrap().lifetime().b;
    for (root, sense) in [(0.154531436004674, -1.), (4.401722540656942, 1.)] {
        close(second(root), 1.);
        assert!((second(root + 1e-6) - 1.) * sense > 0.);
        assert!((second(root - 1e-6) - 1.) * sense < 0.);
    }
    let sum = |k| C::new(k, 3., 0.8, 0.5).unwrap().lifetime();
    close(sum(0.25).a, sum(0.75).a);
    assert!(sum(0.25).b > 1. && sum(0.75).b < 1.);
    let reflector = C::new(1., 2., 0.8, 0.5).unwrap().lifetime();
    close(reflector.a, 0.);
    assert!(reflector.b < 1.);
}
