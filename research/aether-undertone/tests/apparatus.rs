#![forbid(unsafe_code)]
use aether_undertone::{apparatus::*, Cascade, Chain, Light, Material, Pair};
use std::collections::VecDeque;

fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() < 5e-13 * (1. + x.abs() + y.abs()),
        "{x:e} versus {y:e}"
    );
}

fn pair() -> Pair {
    Pair::cold(specimen(), 0.).unwrap()
}

#[test]
fn a_shared_heat_exchange_does_not_duplicate_energy_or_create_a_sign() {
    for rate in [0., 1. / 32768., 0.125, 0.5] {
        let mut m = Pair::cold(specimen(), rate).unwrap();
        let mut swapped = m.clone();
        for k in 0..512 {
            let x = Light {
                left: (k % 7) as f64 / 11.,
                right: if k % 11 == 3 { 0.2 } else { 0. },
            };
            let before = m.stock().total() + x.energy();
            let o = m.reflect(x).unwrap();
            let p = swapped
                .reflect(Light {
                    left: x.left,
                    right: -x.right,
                })
                .unwrap();
            close(before, m.stock().total() + o.cooled + o.light.energy());
            assert_eq!((o.light.left, o.light.right), (p.light.right, p.light.left));
            if rate == 0.5 {
                assert_eq!(m.arms()[0].heat(), m.arms()[1].heat());
            }
        }
    }
}

#[test]
fn simultaneous_paths_match_independent_first_in_first_out_guides() {
    let mut expected = [pair(), pair(), pair()];
    for delay in [1, 5, 30] {
        let gain = 0.37;
        let mut rig = Cascade::connect(expected.to_vec(), gain, delay).unwrap();
        let mut paths: [VecDeque<f64>; 2] =
            std::array::from_fn(|_| VecDeque::from(vec![0.; delay]));
        for k in 0..173 {
            let lamps = [k as f64 / 123., -0.18, 0.02];
            let before = rig.stored();
            let actual = rig.step(&lamps).unwrap();
            let y = [
                0.,
                paths[0].pop_front().unwrap(),
                paths[1].pop_front().unwrap(),
            ];
            close(actual.delivered, y[1] * y[1] + y[2] * y[2]);
            for i in 0..3 {
                let out = expected[i]
                    .reflect(Light {
                        left: lamps[i],
                        right: y[i],
                    })
                    .unwrap();
                if i == 2 {
                    assert_eq!(actual.light, out.light);
                } else {
                    paths[i].push_back(gain * out.light.mix().right);
                }
            }
            close(
                before + actual.incident,
                rig.stored() + actual.cooled + actual.escaped + actual.light.energy(),
            );
        }
        let (pairs, flight) = rig.disconnect();
        close(flight, paths.iter().flatten().map(|x| x * x).sum());
        for (a, b) in pairs.iter().zip(&expected) {
            assert_eq!(a.stock(), b.stock());
        }
    }
}

#[test]
fn guide_keeps_absolute_delay_and_books_both_junction_outputs() {
    for t in [0., 0.25, 0.5, 1.] {
        let mut g = Guide::new(12, t).unwrap();
        for k in 0..100 {
            let x = if k == 0 { 1. } else { 0. };
            let before = g.energy();
            let y = g.couple(x, -0.5).unwrap();
            let arriving = if k == 12 { 1. } else { 0. };
            close(y.input, t * arriving - (1. - t * t).sqrt() * 0.5);
            close(
                before + x * x + 0.25,
                g.energy() + y.input * y.input + y.rejected * y.rejected,
            );
        }
    }
}

#[test]
fn a_ring_matches_an_explicit_old_layer_including_its_single_line_limit() {
    for n in 1..=4 {
        let mut lines = vec![Chain::cold(specimen()).unwrap(); n];
        let mut rig = Ring::close(lines.clone(), 3, 0.25).unwrap();
        let mut queue = VecDeque::from(vec![vec![0.; n]; 3]);
        let mut ports = vec![0.; n];
        let r = 0.9375_f64.sqrt();
        for k in 0..500 {
            let lamps = (0..n)
                .map(|i| ((k * 17 + i * 3) % 43) as f64 / 61. - 0.3)
                .collect::<Vec<_>>();
            let before = rig.stored();
            let bath = rig.step(&lamps, &mut ports).unwrap();
            let arrived = queue.pop_front().unwrap();
            let mut outgoing = vec![0.; n];
            for i in 0..n {
                let from = arrived[(i + n - 1) % n];
                close(ports[i], r * from - 0.25 * lamps[i]);
                outgoing[i] = reflect(&mut lines[i], 0.25 * from + r * lamps[i])
                    .unwrap()
                    .light
                    .left;
            }
            queue.push_back(outgoing);
            close(
                before + lamps.iter().map(|x| x * x).sum::<f64>(),
                rig.stored() + bath + ports.iter().map(|x| x * x).sum::<f64>(),
            );
        }
    }
}

#[test]
fn a_bad_port_or_path_never_advances_a_prefix() {
    let wrong = Material {
        right: 0.1,
        ..specimen()
    };
    assert!(Pair::cold(wrong, 0.).is_err());
    assert!(Pair::cold(specimen(), f64::NAN).is_err());
    assert!(Pair::from_arms(
        [
            Chain::cold(specimen()).unwrap(),
            Chain::cold(Material::default()).unwrap()
        ],
        0.
    )
    .is_err());
    assert!(Guide::new(0, 1.).is_err());
    assert!(Guide::new(1, 1.01).is_err());
    let mut m = pair();
    assert!(m
        .reflect(Light {
            left: 0.,
            right: f64::NAN
        })
        .is_err());
    assert_eq!(m.stock().total(), 0.);
    assert!(Cascade::connect(vec![pair()], 0.25, 2).is_err());
    let mut paths = Cascade::connect(vec![pair(), pair()], 0.5, 3).unwrap();
    assert!(paths.step(&[1.]).is_err());
    assert!(paths.step(&[1., f64::INFINITY]).is_err());
    assert_eq!(paths.stored(), 0.);
    assert!(Ring::close(vec![Chain::cold(wrong).unwrap()], 2, 1.).is_err());
    let mut ring = Ring::close(vec![Chain::cold(specimen()).unwrap(); 2], 2, 0.5).unwrap();
    let mut ports = [5., 6.];
    assert!(ring.step(&[1., f64::NAN], &mut ports).is_err());
    assert_eq!(ports, [5., 6.]);
    assert_eq!(ring.stored(), 0.);
}

#[test]
fn observations_exclude_the_gap_between_windows() {
    let mut r = Reading::default();
    assert_eq!(r.fractions(), None);
    for k in 0..SPAN {
        let out = if (SPAN - 4 * WINDOW..SPAN - WINDOW).contains(&k) {
            10.
        } else if k >= SPAN - WINDOW {
            1.
        } else {
            2.
        };
        r.collect(k, 2., out);
    }
    assert_eq!(r.fractions(), Some([1., 0.25]));
    assert_eq!(r.last_in, (WINDOW * 4) as f64);
}
