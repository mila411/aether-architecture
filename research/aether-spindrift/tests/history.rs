#![forbid(unsafe_code)]
use aether_spindrift::{bench::*, *};

fn off(_: usize) -> (Beam, bool) {
    (Beam::OFF, true)
}

#[test]
fn a_completed_sheet_can_have_no_physical_receipt() {
    let law = Law {
        capture: Capture::Mix(0.),
        ..Law::default()
    };
    let mut a = Sheet::new(32, law, DOSE);
    let mut b = a.clone();
    let mut jobs = [0; 2];
    for t in 0..=80 {
        for (j, s) in [&mut a, &mut b].into_iter().enumerate() {
            s.step(
                |i| {
                    if t == 0 {
                        (Beam::new(H * 2., false), j == 0)
                    } else {
                        off(i)
                    }
                },
                |_, e| jobs[j] += usize::from(e.paid()),
                |_, _| {},
            );
        }
        assert_eq!(a, b)
    }
    assert_eq!(jobs, [32, 0]);
}
#[test]
fn travelling_stock_can_replace_two_prior_jobs() {
    let mut a = prepare("warm");
    let mut b = prepare("substitute");
    assert_ne!(a, b);
    assert_eq!(a.state().energy(), b.state().energy());
    assert_eq!(a.state().amount(), b.state().amount());
    let mut jobs = [vec![], vec![]];
    for t in 0..=32 {
        for (j, s) in [&mut a, &mut b].into_iter().enumerate() {
            s.step(
                |i| input(["warm", "substitute"][j], i, t),
                |i, e| {
                    if e.paid() {
                        jobs[j].push((t, i))
                    }
                },
                |_, _| {},
            );
        }
        assert_eq!(a, b);
    }
    assert_eq!(jobs[0], [(0, WEST), (0, EAST), (8, MID)]);
    assert_eq!(jobs[1], [(8, MID)]);
}

#[test]
fn a_single_dose_can_launch_at_home_again() {
    let mut law = Law {
        hops: 8,
        ..Law::default()
    };
    law.foam.spread = 1. / 64.;
    let mut s = Sheet::new(32, law, 0);
    s.sites[0].loose = DOSE;
    let mut jobs = Vec::new();
    for t in 0..=80 {
        s.step(
            |i| {
                if i == 0 && t == 0 {
                    (Beam::new(H * 3., false), true)
                } else {
                    off(i)
                }
            },
            |i, e| {
                if e.paid() {
                    jobs.push((t, i, e.work))
                }
            },
            |i, k| {
                if t == 15 && i == 0 {
                    assert_eq!(k.amount, DOSE);
                    assert!(law.foam.ceiling(k.prior.energy()) < law.foam.quantum);
                    assert!(k.gain() > 0.);
                }
            },
        );
        assert_eq!(s.state().amount(), DOSE);
    }
    assert_eq!(jobs, [(0, 0, 0.125), (8, 16, 0.125), (16, 0, 0.125)]);
    assert!(law.foam.ceiling(s.state().usable()) < law.foam.quantum)
}
#[test]
fn the_last_readable_collision_need_not_launch() {
    let mut words = vec![vec![true; 17], vec![true; 2]];
    words.push((0..31).map(|i| i % 4 != 0).collect());
    for word in words {
        let c = Comb::clear(4);
        let mut s = c.sheet(&word);
        let n = word.len();
        for t in 0..=160 {
            let mut jobs = vec![false; 4 * n];
            let mut received = vec![false; 4 * n];
            s.step(
                |i| if t == 0 { c.pulse(i) } else { off(i) },
                |i, e| jobs[i] = e.paid(),
                |i, k| received[i] = k.amount > 0,
            );
            let map = |k| {
                let mut event = vec![false; 4 * n];
                for j in 0..n {
                    event[(4 * j + 2 * k) % (4 * n)] = word[j] && word[(j + k) % n];
                }
                event
            };
            if t <= 4 {
                assert_eq!(jobs, map(t));
                assert_eq!(received, map(t + 1));
            } else {
                assert!(!jobs.iter().any(|&x| x))
            }
        }
        assert_eq!(s.state().flying, 0)
    }
}

#[test]
fn averaging_with_no_kinetic_input_has_no_roundoff_side_effect() {
    let mut q = Site {
        motion: Motion {
            right: 1e-24,
            left: -1.,
        },
        ..Site::default()
    };
    let before = q.motion;
    q.settle(
        Law {
            capture: Capture::Mix(0.),
            ..Law::default()
        },
        DOSE,
    );
    assert_eq!(q.motion, before);
    assert_eq!(q.heat, 0.125);
}

#[test]
fn the_first_alias_survives_a_physical_replay() {
    use aether_spindrift::readout::*;
    let record_of = |code: &str| record(&code.bytes().map(|v| v == b'1').collect::<Vec<_>>());
    let a = record_of("0000010010100001011");
    let b = record_of("0000010100100001101");
    assert_eq!(a, b);
    assert!(representative(9483, 19) && representative(10509, 19));
    assert_eq!(a, projection(19, 9483));
    assert_eq!(a, projection(19, 10509));
    assert_eq!(candidates(8, &record_of("11011000")), vec![27]);
    assert_eq!(candidates(8, &record_of("11100100")), vec![39]);
    assert_eq!(record_of("00011011"), record_of("11011000"));
}
