#![forbid(unsafe_code)]
use aether_foam::*;

#[test]
fn no_receiver_state_and_no_work_without_overlap() {
    assert_eq!(std::mem::size_of::<Motion>(), 16);
    for x in [-12., -0.5, 0., 0.75, 3.] {
        let mut m = Motion { right: x, left: 0. };
        let old = m;
        let y = Material::engine().encounter(&mut m, Beam::OFF, true);
        assert_eq!(m, old);
        assert_eq!(y, Event::default());
    }
}
#[test]
fn both_optical_exits_and_the_paid_load_balance() {
    for base in [Material::default(), Material::engine()] {
        for restitution in [0., 0.25, 1.] {
            for conversion in [0., 0.5, 1.] {
                let law = Material {
                    conversion,
                    restitution,
                    ..base
                };
                for right in [-3., -0.5, 0., 2., 9.] {
                    for left in [-4., 0., 1., 5.] {
                        for ray in [DARK, H, V * 4., aether_shoal::phase(H + V, 0.37) * 3.] {
                            let x = Beam::new(ray, false);
                            for connected in [true, false] {
                                let mut m = Motion { right, left };
                                let before = m.energy() + ray.energy();
                                let mut mirrored = m.reflected();
                                let mut reversed = m.reversed();
                                let y = law.encounter(&mut m, x, connected);
                                let z = law.encounter(&mut mirrored, x, connected);
                                let t = law.encounter(&mut reversed, x.reverse(), connected);
                                assert_eq!(m, mirrored.reflected());
                                assert_eq!(m, reversed.reversed());
                                assert_eq!(y.light.even, z.light.even);
                                assert_eq!(y.light.odd, -z.light.odd);
                                assert_eq!(y.light.even, -t.light.even);
                                assert_eq!(y.light.odd, -t.light.odd);
                                assert!(
                                    (before - m.energy() - y.spent()).abs() < 5e-13 * (1. + before)
                                );
                                assert!(
                                    (y.light.power() - y.work - y.recoil - y.dump).abs() < 1e-12
                                );
                                assert!(y.recoil >= 0. && (y.recoil == 0. || y.paid()));
                                assert_eq!(law.eject(y).is_some(), y.paid());
                                let mass = law.eject(y).unwrap_or_default();
                                assert!((mass.energy() - y.work).abs() < 1e-13);
                                if law.pickup == Pickup::Odd {
                                    assert_eq!(mass.x, 0.);
                                }
                                if x == Beam::OFF {
                                    assert!(y.offer <= law.ceiling(before) + 1e-13);
                                }
                                assert!(!y.paid() || connected);
                            }
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn transport_and_mechanical_energy_close_at_both_kinds_of_boundary() {
    for edge in [Boundary::Ring, Boundary::Open] {
        for stride in [1, 2] {
            for spread in [0., 0.125, 0.5] {
                for n in [3, 7, 16, 33] {
                    let mut s = Water::new(
                        n,
                        Material {
                            stride,
                            spread,
                            ..Material::engine()
                        },
                        edge,
                    );
                    for t in 0..48 {
                        let initial = s.energy();
                        let l = s.step(
                            |i| {
                                let ray = if (i * 7 + t) % 9 == 0 { H * 3.5 } else { DARK };
                                (Beam::new(ray, t % 2 == 0), i % 2 == 0)
                            },
                            |_, _| {},
                        );
                        assert!(
                            (initial + l.input - s.energy() - l.spent()).abs()
                                < 1e-12 * (1. + initial)
                        );
                        assert!(l.escape >= 0. && l.heat >= 0.);
                        if edge == Boundary::Ring {
                            assert_eq!(l.escape, 0.);
                        }
                    }
                }
            }
        }
    }
}
