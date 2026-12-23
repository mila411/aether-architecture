#![forbid(unsafe_code)]
use aether_vestige::{field::*, glass::*, launch::Launch};

#[test]
fn a_flight_costs_the_emitter_exactly_what_it_brings() {
    for imbalance in [-1., -0.25, 0., 0.25, 1.] {
        for reverse_second in [false, true] {
            let g = Glass {
                imbalance,
                reverse_second,
                ..Glass::default()
            };
            let mut r = Receiver::cold(g);
            let mut input = 0.;
            let mut output = 0.;
            for t in 0..55 {
                let f = match t {
                    0 => Some(Flash {
                        port: 1,
                        work: 0.0625,
                    }),
                    21 => Some(Flash {
                        port: -1,
                        work: 0.013,
                    }),
                    _ => None,
                };
                let c = r.step(f);
                if t == 0 {
                    assert_eq!(c.hit.rays.energy(), 0.);
                }
                input += f.map_or(0., |v| v.work);
                output += c.lost_light + c.flash.map_or(0., |u| u.work);
                assert!((input - output - r.energy()).abs() < 2e-15);
            }
        }
    }
}

#[test]
fn dependence_on_old_motion_is_not_a_label_on_the_late_light() {
    for seed in [Launch::twist(), Launch::pair()] {
        for local in [seed, seed.reflected()] {
            let mut w = World::dark(
                Bonds::stack(Wiring::Advance),
                Material {
                    load: 1. / 16.,
                    ..Material::default()
                },
            );
            seed.column(&mut w);
            local.at(&mut w, 0);
            let mut r = Receiver::cold(Glass::default());
            let mut cleared = r;
            let mut pay = vec![];
            let mut restore = vec![];
            for t in 0..48 {
                let f = w.port(0);
                let x = r.step(f);
                let y = cleared.step(f);
                assert_eq!(x.hit.rays, y.hit.rays);
                if t == 23 {
                    assert!(cleared.clear_motion() > 0.);
                }
                if let Some(v) = x.flash {
                    pay.push((t, v.port));
                }
                if let Some(v) = y.flash {
                    restore.push((t, v.port));
                }
            }
            if seed == Launch::twist() && local != seed {
                assert_eq!(pay, [(47, 1)]);
                assert_eq!(restore[0], (41, -1));
            } else if seed == Launch::pair() && local == seed {
                assert_eq!(pay, [(41, 1)]);
                assert_eq!(restore[0], (40, 1));
            } else {
                assert!(pay.is_empty());
            }
        }
    }
}

#[test]
fn unresolved_turn_cannot_make_a_payment() {
    use aether_vestige::Rotor;
    let m = Material {
        load: 1. / 16.,
        ..Material::default()
    };
    assert!(m
        .resolved(Rotor { q: 0., p: 8. }, aether_vestige::Light::DARK)
        .is_none());
    let mut glass = Receiver::cold(Glass {
        scale: 1. / 4096.,
        material: Material {
            law: aether_vestige::Law {
                overlap: 1. / 64.,
                ..m.law
            },
            ..m
        },
        ..Glass::default()
    });
    glass.step(Some(Flash {
        port: 1,
        work: 64. / 4096.,
    }));
    let old = glass.energy();
    assert!(glass.try_step(None).is_none());
    assert_eq!(glass.energy(), old);
}
