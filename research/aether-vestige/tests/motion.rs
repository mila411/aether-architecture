#![forbid(unsafe_code)]
use aether_vestige::{field::*, Light, Rotor};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[test]
fn permutations_are_paid_once_including_asymmetric_light() {
    for wiring in [
        Wiring::Ring,
        Wiring::Advance,
        Wiring::Reciprocal,
        Wiring::Splice,
    ] {
        let bonds = Bonds {
            width: 7,
            depth: 5,
            wiring,
        };
        let n = bonds.width * bonds.depth;
        let mut a = vec![];
        let mut b = vec![];
        for i in 0..n {
            let (j, k) = bonds.receivers(i);
            a.push(j);
            b.push(k);
            if matches!(wiring, Wiring::Ring | Wiring::Reciprocal) {
                assert_eq!(bonds.receivers(j).1, i);
            }
        }
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, (0..n).collect::<Vec<_>>());
        assert_eq!(a, b);
        let material = Material {
            load: 1. / 16.,
            ..Material::default()
        };
        let mut w = World::uniform(bonds, material, start());
        w.illuminate(4, Light::new(-0.5, 0.25));
        let initial = w.energy();
        let mut reverse = w.clone();
        let mut unwatched = w.clone();
        let mut port = w.clone();
        let mut paid = 0.;
        for _ in 0..96 {
            let mut want = None;
            w.inspect(false, |i, c| {
                assert!((-PI..PI).contains(&c.after.q));
                assert!((c.arc + c.before.q - c.after.q - TAU * f64::from(c.crest)).abs() < 1e-14);
                let balance = material.law.energy(c.before) + c.rays.energy()
                    - material.law.energy(c.after)
                    - c.out.energy()
                    - c.paid;
                assert!(balance.abs() < 2e-14);
                paid += c.paid;
                if i == 0 {
                    want = c.flash()
                }
            });
            reverse.inspect(true, |_, _| {});
            unwatched.drift();
            assert_eq!(port.port(0), want);
            assert_eq!(w, reverse);
            assert_eq!(w, unwatched);
            assert_eq!(w, port);
            assert!((w.energy() + paid - initial).abs() < 2e-12);
        }
        assert!(paid > 0.);
    }
}

#[test]
fn a_cold_pair_can_start_the_motion_and_the_light_is_spent() {
    let m = Material::default();
    let hit = m.meet(Rotor::default(), Light::new(2., 2.));
    assert_eq!(hit.out, Light::DARK);
    assert_eq!(hit.after, m.meet(Rotor { q: 0., p: 2. }, Light::DARK).after);
    assert_eq!(hit.crest, 0);
    assert_eq!(hit.flash(), None);
}

#[test]
fn the_top_is_a_real_crossing_and_has_a_price() {
    for load in [0., 1. / 64., 1.] {
        let m = Material {
            load,
            ..Material::default()
        };
        for p in [-2., 2.] {
            let q = -FRAC_PI_2 * p / 2.;
            let mut r = Rotor { q, p };
            for t in 0..3 {
                let c = m.meet(r, Light::DARK);
                if t == 2 {
                    assert_eq!(c.crest, p.signum() as i8);
                    assert_eq!(c.flash().is_some(), load > 0.);
                    assert_eq!(c.paid > 0., load > 0.);
                    if load == 1. {
                        assert!((m.law.energy(c.after) - 1.).abs() < 2e-15);
                    }
                } else {
                    assert_eq!(c.crest, 0);
                    assert_eq!(c.paid, 0.);
                }
                r = c.after;
            }
        }
    }
}

#[test]
fn wrapping_preserves_the_earlier_unloaded_path_within_roundoff() {
    use aether_knock::closed::Ring;
    let m = Material::default();
    let mut old = Ring::new(WIDTH, m.law, start());
    let mut world = World::uniform(
        Bonds {
            width: WIDTH,
            depth: 1,
            wiring: Wiring::Ring,
        },
        m,
        start(),
    );
    for _ in 0..48 {
        let got = world.rays()[0];
        let (sample, _) = old.step(false, |_, _| {});
        world.drift();
        let r = world.motion()[0];
        for (x, y) in [
            (got.a, sample.got.a),
            (got.b, sample.got.b),
            (old.origin().p, r.p),
            (old.origin().q.sin(), r.q.sin()),
            (old.origin().q.cos(), r.q.cos()),
        ] {
            assert!((x - y).abs() < 1e-9, "{x} vs {y}");
        }
    }
}
