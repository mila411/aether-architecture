#![forbid(unsafe_code)]
use aether_landfall::{Draw, Radiance, NORMAL};
use std::collections::BTreeMap;

const REST: [f64; 3] = [-2., 0.5, 1.];
const INPUT: [f64; 4] = [1., 0.25, -1., -0.25];

#[test]
fn every_quartet_history_for_the_alternating_flashes() {
    // Literal forward expansion. Group equal incident quartets but
    // include the weight of every ranked choice producing each one.
    let mut paths = vec![(REST.to_vec(), 1., true, true)];
    for (i, v) in INPUT.into_iter().enumerate() {
        let mut next = vec![];
        for (mut s, p, signs, turns) in paths {
            s.push(v);
            s.sort_unstable_by(f64::total_cmp);
            let mut choices = BTreeMap::new();
            let mut total = 0.;
            assert!((4..=7).contains(&s.len()));
            for mask in 0..1usize << s.len() {
                if mask.count_ones() != 4 {
                    continue;
                }
                let mut q = [0u64; 4];
                let mut k = 0;
                let mut w = 1.;
                for (j, x) in s.iter().enumerate() {
                    if mask & (1 << j) != 0 {
                        q[k] = x.to_bits();
                        w *= x * x;
                        k += 1;
                    }
                }
                *choices.entry(q).or_insert(0.) += w;
                total += w;
            }
            for (q, w) in choices {
                let x = q.map(f64::from_bits);
                let mut r = s.clone();
                for a in x {
                    r.remove(r.iter().position(|v| *v == a).unwrap());
                }
                let e = NORMAL.meet(x);
                r.extend(e.light().into_iter().filter(|&x| x != 0.));
                r.sort_unstable_by(f64::total_cmp);
                let signs = signs
                    && e.acts() == [1, 0, 1, 0][i]
                    && e.strokes().iter().sum::<i8>() == [1, 0, -1, 0][i];
                let turns = turns && e.bodies() == [1, 0, 1, 0][i];
                next.push((r, p * w / total, signs, turns));
            }
        }
        paths = next;
    }
    assert_eq!(paths.len(), 1098);
    let (mut home, mut both, mut total) = (0., 0., 0.);
    for (s, p, signs, turns) in paths {
        total += p;
        assert_eq!(s == REST, s.len() < 4);
        assert_eq!(s == REST, signs);
        if turns {
            both += p;
        }
        if s == REST {
            assert!(turns);
            home += p;
        }
    }
    assert!((total - 1.).abs() < 1e-12);
    assert!((both - 9. / 1289.).abs() < 1e-15);
    assert!((home - (9f64 / 1289.).powi(2)).abs() < 1e-17);
}

#[test]
fn an_extra_report_leaves_two_more_fronts() {
    for charge in [0., 1. / 64., 1. / 4096.] {
        let mut gas = Radiance::new(REST.to_vec());
        let mut draw = Draw::new(2130);
        let law = NORMAL.with_report(charge);
        for v in INPUT {
            gas.admit(v);
            gas.stir(law, &mut draw).unwrap().unwrap();
        }
        if charge == 0. {
            assert_eq!(gas.light(), REST);
            assert!(gas.stir(law, &mut draw).unwrap().is_none());
        } else {
            let small = charge / (4. * (2. + (4. - charge).sqrt()));
            let state = gas.light();
            assert_eq!(state.len(), 5);
            assert_eq!(state[1], state[2]);
            assert!((state[1] + small).abs() < 2e-16);
            assert_eq!(gas.stir(law, &mut draw).unwrap().unwrap().1.acts(), 2);
        }
    }
}
