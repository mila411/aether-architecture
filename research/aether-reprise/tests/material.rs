#![forbid(unsafe_code)]
use aether_harp::Lamp;
use aether_reprise::{Apparatus, Material, Port};

fn same(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 2e-14 * a.abs().max(b.abs()).max(1e-24),
        "{a} != {b}"
    )
}
#[test]
fn both_directions_pay_the_same_impulse_law() {
    for mass in [0.5, 0.999, 1.0, 1.001, 2.0] {
        for e in [0., 0.25, 0.8, 1.] {
            let m = Material {
                mass,
                restitution: e,
                ..Material::default()
            };
            for (v, u) in [
                (0., 0.),
                (0.025, 0.),
                (0., -0.003),
                (-0.0001, 0.022),
                (1e-26, 0.),
            ] {
                let j = m.exchange(v, u);
                same(j.arm + mass * j.bob, v + mass * u);
                same(j.arm - j.bob, -e * (v - u));
                same(
                    0.5 * (v * v + mass * u * u),
                    j.heat + 0.5 * (j.arm * j.arm + mass * j.bob * j.bob),
                );
                assert!(j.heat >= 0.);
                let rev = m.exchange(-v, -u);
                assert_eq!((j.arm, j.bob, j.heat), (-rev.arm, -rev.bob, rev.heat));
            }
        }
    }
}
#[test]
fn an_equal_mass_takes_everything_and_can_give_it_back() {
    let m = Material::default();
    for speed in [0., 1e-36, -0.023] {
        let first = m.exchange(speed, 0.);
        assert_eq!((first.arm, first.bob, first.heat), (0., speed, 0.));
        let second = m.exchange(0., -speed);
        assert_eq!((second.arm, second.bob, second.heat), (-speed, 0., 0.));
    }
}
#[test]
fn bad_materials_and_invalid_steps_fail_closed() {
    for m in [
        Material {
            mass: 0.,
            ..Material::default()
        },
        Material {
            linear: f64::NAN,
            ..Material::default()
        },
        Material {
            cubic: f64::INFINITY,
            ..Material::default()
        },
        Material {
            friction: -0.1,
            ..Material::default()
        },
        Material {
            restitution: 1.01,
            ..Material::default()
        },
    ] {
        assert!(m.validate().is_err())
    }
    let mut x = Apparatus::new(
        Lamp {
            axial: -0.125,
            spin: 0.,
        },
        Material::default(),
        Port::Coupled,
    )
    .unwrap();
    for h in [0., 0.126, f64::NAN, -1.] {
        assert!(x.advance(h, false, |_, _| panic!()).is_err());
        assert!(x.quiet())
    }
}
#[test]
fn translation_by_itself_does_no_work() {
    for port in [Port::Open, Port::Coupled, Port::Absorber] {
        let mut a = Apparatus::new(
            Lamp {
                axial: -0.125,
                spin: 0.,
            },
            Material::default(),
            port,
        )
        .unwrap();
        let start = a.energy();
        for _ in 0..4096 {
            let loss = a.advance(0.125, false, |_, _| panic!()).unwrap();
            assert!(a.quiet());
            assert_eq!(loss.total(), 0.);
            assert_eq!(a.energy(), start);
            assert_eq!(a.recipient_energy(), 0.)
        }
    }
}
