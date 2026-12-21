#![forbid(unsafe_code)]
use aether_foam::{Boundary, Water};
use aether_spindrift::*;

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 2e-12 * (1. + x.abs()), "{x} != {y}");
}

#[test]
fn isolated_flights_agree_with_kinematics_including_crossings() {
    for n in [3, 5, 10] {
        let m = n * RESOLUTION;
        for distance in 1..m {
            for start in [0, m - 1, m / 2] {
                let mut s = Sheet::new(
                    n,
                    Law {
                        hops: 1,
                        ..Law::default()
                    },
                    0,
                );
                s.stream[start].right = 1;
                s.stream[(start + distance) % m].left = 1;
                for t in 1..=distance.div_ceil(2) {
                    let mut parts = vec![0; n];
                    let spill = s.fly(s.particle_edges().loop_back(), &mut parts);
                    parts[0] += spill;
                    if 2 * t < distance {
                        assert_eq!(s.state().flying, DOSE);
                        assert_eq!(parts.iter().sum::<u64>(), 0);
                    } else {
                        let x = (2 * start + distance) % (2 * m);
                        let mut want = vec![0; n];
                        want[x / 8] = 8 - (x % 8) as u64;
                        want[(x / 8 + 1) % n] = (x % 8) as u64;
                        assert_eq!(parts, want);
                        assert_eq!(s.state().flying, 0);
                    }
                }
            }
        }
    }
}

#[test]
fn an_impact_preserves_cost_and_can_remove_old_motion() {
    let mut cooling = false;
    for capture in [
        Capture::Mix(0.),
        Capture::Mix(0.5),
        Capture::Mix(-0.5),
        Capture::Mix(1.),
        Capture::Matched(0.25),
    ] {
        let law = Law {
            capture,
            ..Law::default()
        };
        for amount in 1..=17 {
            for right in [-1., 0., 0.5] {
                for left in [-0.4, 0., 0.9] {
                    let mut site = Site {
                        motion: Motion { right, left },
                        ..Site::default()
                    };
                    let y = site.settle(law, amount);
                    close(y.gain() + y.heat, y.incident);
                    close(site.motion.right - site.motion.left, right - left);
                    assert_eq!(site.loose, amount);
                    assert!(site.heat >= 0.);
                    cooling |= y.gain() < 0.;
                }
            }
        }
    }
    assert!(cooling);
}
#[test]
fn mass_momentum_and_energy_survive_local_drives() {
    for hops in 1..=8 {
        for capture in [
            Capture::Mix(-0.5),
            Capture::Pass,
            Capture::Mix(0.5),
            Capture::Matched(0.75),
        ] {
            let law = Law {
                hops,
                capture,
                ..Law::default()
            };
            let mut s = Sheet::new(17, law, 3 * DOSE);
            s.stream[7].left = 2;
            s.stream[3].right = 1;
            let init = s.state();
            let mut total = init.energy();
            for t in 0..64 {
                let front = |i: usize| {
                    if (i * 31 + t) % 13 == 0 {
                        (Beam::new(H * 4., (i + t) % 2 == 1), true)
                    } else {
                        (Beam::OFF, true)
                    }
                };
                let mut launches = 0;
                let mut deposit = 0;
                let old = s.state();
                s.step(
                    front,
                    |i, e| {
                        total += front(i).0.ray.energy() - e.reflected.energy() - e.light.power();
                        launches += u64::from(e.paid());
                    },
                    |_, y| deposit += y.amount,
                );
                let next = s.state();
                assert_eq!(next.amount(), init.amount());
                assert_eq!(next.flying + deposit, old.flying + DOSE * launches);
                assert_eq!(next.momentum, init.momentum);
                close(next.energy(), total);
                assert!(next.heat >= old.heat);
            }
        }
    }
}
#[test]
fn unbroken_flight_reproduces_foam_until_supply_runs_out() {
    for stride in [1, 2] {
        let foam = Material {
            stride,
            ..Material::engine()
        };
        let mut s = Sheet::new(
            32,
            Law {
                foam,
                capture: Capture::Pass,
                ..Law::default()
            },
            50 * DOSE,
        );
        let mut base = Water::new(32, foam, Boundary::Ring);
        for t in 0..48 {
            let x = |i: usize| {
                (
                    if (i + 5 * t) % 37 == 0 {
                        Beam::new(V * 3., false)
                    } else {
                        Beam::OFF
                    },
                    true,
                )
            };
            let mut want = Vec::new();
            base.step(x, |_, e| want.push(e));
            s.step(
                x,
                |i, e| assert_eq!(e, want[i]),
                |_, y| assert_eq!(y.amount, 0),
            );
            for (a, b) in s.sites.iter().zip(&base.field) {
                assert_eq!(a.motion, *b)
            }
        }
    }
}
#[test]
fn no_dose_means_no_launch() {
    for stock in 0..=8 {
        let mut s = Sheet::new(7, Law::default(), stock);
        s.illuminate(
            |_| (Beam::new(H * 4., false), true),
            |_, e| assert_eq!(e.paid(), stock == 8),
        );
        assert_eq!(s.state().amount(), 7 * stock)
    }
}
