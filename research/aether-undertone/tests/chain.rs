#![forbid(unsafe_code)]
use aether_undertone::{Chain, Light, Material, Order};

fn close(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 5e-13 * (1. + a.abs() + b.abs()),
        "{a:e} {b:e}"
    );
}

fn beam() -> impl Iterator<Item = Light> {
    (0..257).map(|i| Light {
        left: ((37 * i + 6) % 61) as f64 / 31. - 1.,
        right: ((13 * i + 9) % 47) as f64 / 23. - 1.,
    })
}

#[test]
fn every_junction_pays_for_both_exits_motion_heat_and_cooling() {
    for law in [
        Material::default(),
        Material {
            sites: 3,
            cut: Some(1),
            loss: 1.,
            cooling: 1.,
            diffusion: 0.5,
            left: 1.,
            right: 1.,
            ..Default::default()
        },
        Material {
            sites: 12,
            order: Order::RightFirst,
            loss: 0.,
            right: 0.63,
            link: 1.,
            ..Default::default()
        },
        Material {
            sites: 13,
            cut: Some(6),
            link: 0.21,
            right: 0.18,
            diffusion: 0.49,
            ..Default::default()
        },
    ] {
        let mut m = Chain::cold(law).unwrap();
        for input in beam() {
            let s = m.stock();
            let o = m.step(input).unwrap();
            close(
                s.total() + input.energy(),
                m.stock().total() + o.light.energy() + o.cooled,
            );
            close(o.cooled, s.heat * law.cooling);
            assert!(m.heat().iter().all(|&h| h >= 0.));
        }
    }
}

#[test]
fn a_cut_preserves_each_side_and_does_not_conduct_heat() {
    let l = Material {
        sites: 6,
        ..Default::default()
    };
    let mut small = Chain::cold(l).unwrap();
    let mut cut = Chain::cold(Material {
        sites: 18,
        cut: Some(6),
        ..l
    })
    .unwrap();
    for u in beam() {
        let input = Light {
            left: u.left,
            right: 0.,
        };
        assert_eq!(small.step(input).unwrap(), cut.step(input).unwrap());
        assert_eq!(small.velocity(), &cut.velocity()[..6]);
        assert_eq!(small.heat(), &cut.heat()[..6]);
        assert!(cut.velocity()[6..]
            .iter()
            .chain(&cut.heat()[6..])
            .chain(&cut.strain()[5..])
            .all(|&x| x == 0.));
    }
}

#[test]
fn mechanical_front_moves_at_most_one_site_per_contact() {
    for order in [Order::LeftFirst, Order::RightFirst] {
        let l = Material {
            sites: 16,
            left: 1.,
            right: 1.,
            order,
            ..Default::default()
        };
        let mut m = Chain::cold(l).unwrap();
        for k in 0..16 {
            let exit = m
                .step(Light {
                    left: if k == 0 { 1. } else { 0. },
                    right: 0.,
                })
                .unwrap();
            if k < 15 {
                assert_eq!(exit.light.right, 0.);
                assert!(m.velocity()[k + 2..].iter().all(|&x| x == 0.));
            } else {
                assert_ne!(exit.light.right, 0.);
            }
        }
    }
}

#[test]
fn mirror_symmetry_requires_reversing_sweep_order() {
    let mut a = Chain::cold(Material {
        sites: 14,
        left: 0.81,
        right: 0.34,
        ..Default::default()
    })
    .unwrap();
    let mut b = Chain::cold(Material {
        sites: 14,
        left: 0.34,
        right: 0.81,
        order: Order::RightFirst,
        ..Default::default()
    })
    .unwrap();
    for u in beam() {
        let first = a.step(u).unwrap();
        let second = b
            .step(Light {
                left: u.right,
                right: u.left,
            })
            .unwrap();
        close(first.light.left, second.light.right);
        close(first.light.right, second.light.left);
        close(first.cooled, second.cooled);
        for (x, y) in a.strain().iter().zip(b.strain().iter().rev()) {
            close(*x, -*y);
        }
    }
}

#[test]
fn heat_alone_cannot_emit_and_fields_suffice_for_restart() {
    let law = Material {
        sites: 8,
        ..Default::default()
    };
    let mut m = Chain::prepare(law, &[0.; 8], &[0.; 7], &[1., 0., 0., 0., 0., 0., 0., 0.]).unwrap();
    assert_eq!(m.step(Light::DARK).unwrap().light, Light::DARK);
    close(m.heat()[0], (1. - law.cooling) * (1. - law.diffusion));
    close(m.heat()[1], (1. - law.cooling) * law.diffusion);
    assert_eq!(&m.heat()[2..], &[0.; 6]);
    for input in beam() {
        m.step(input).unwrap();
    }
    let mut copy = Chain::prepare(law, m.velocity(), m.strain(), m.heat()).unwrap();
    for input in beam() {
        assert_eq!(m.step(input).unwrap(), copy.step(input).unwrap());
    }
}

#[test]
fn invalid_inputs_never_advance_state() {
    let base = Material::default();
    for law in [
        Material { sites: 1, ..base },
        Material {
            diffusion: 0.5001,
            ..base
        },
        Material {
            right: f64::NAN,
            ..base
        },
        Material {
            softening: -1.,
            ..base
        },
        Material {
            cut: Some(0),
            ..base
        },
    ] {
        assert!(Chain::cold(law).is_err());
    }
    let small = Material {
        sites: 2,
        cut: Some(1),
        ..base
    };
    assert!(Chain::prepare(small, &[0., 0.], &[1.], &[0., 0.]).is_err());
    assert!(Chain::prepare(small, &[0., 0.], &[0.], &[-0.1, 0.]).is_err());
    assert!(Chain::prepare(small, &[0., f64::NAN], &[0.], &[0., 0.]).is_err());
    let mut m = Chain::cold(small).unwrap();
    assert!(m
        .step(Light {
            left: f64::INFINITY,
            right: 0.
        })
        .is_err());
    assert_eq!(m.stock().total(), 0.);
}
