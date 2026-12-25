#![forbid(unsafe_code)]

use aether_riffle::four::{Eye, Mirror, Ratio, Refinement, Ring, A, DARK, SCALE};
use aether_riffle::{Cell, Field, Mixer, FOUR};
use std::collections::BTreeMap;

#[test]
fn no_direction_fits_in_a_serialized_present() {
    let gas = Mixer::new(FOUR);
    for wave in [A, A.inverted()] {
        assert_eq!(gas.scatter(wave).rows, [(DARK, 1)]);
        assert_eq!(gas.branch(wave, 0), Ok(DARK));
        assert!(gas.branch(wave, 1).is_err());
    }
    assert_eq!(DARK.to_string(), "22222222");
    let renewed = DARK.to_string().parse::<Field<4>>().unwrap();
    let choices = gas.scatter(renewed);
    assert!(choices.count(DARK) > 0);
    assert_eq!(choices.denominator, 1296);
    assert_eq!(choices.count(A), 1);
    assert_eq!(choices.count(A.inverted()), 1);
    let mut counts = BTreeMap::new();
    for j in 0..1296 {
        *counts.entry(gas.branch(renewed, j).unwrap()).or_insert(0) += 1;
    }
    assert_eq!(choices.rows.into_iter().collect::<BTreeMap<_, _>>(), counts);
    for t in [
        "2020",
        "50",
        "55000000",
        "ffff0000",
        "22222222 ",
        "00413120",
        "🔴🔴",
    ] {
        assert!(t.parse::<Field<4>>().is_err())
    }
    assert!(Cell::new(255, 255).is_err());
}

#[test]
fn counting_every_assignment_also_counts_its_reverse() {
    let chain = Ring::default();
    assert_eq!(chain.states().len(), 85);
    let mut ways = 0;
    let mut light = 0;
    for (i, &s) in chain.states().iter().enumerate() {
        let w = u128::from(s.multiplicity());
        ways += w;
        light += w * u128::from(s.energy()[0]);
        let mut mass = 0;
        let mut means = [0i64; 4];
        for &(k, n) in chain.transitions(i) {
            let next = chain.states()[k];
            assert_eq!(next.counts(), [8, 8]);
            let [a, b, c] = next.energy();
            assert_eq!((a + b, c), (64, 64));
            let rev = chain.transitions(k).iter().find(|q| q.0 == i).unwrap().1;
            assert_eq!(
                w * u128::from(n),
                u128::from(rev) * u128::from(next.multiplicity())
            );
            mass += u128::from(n);
            for (x, m) in means.iter_mut().zip(next.light()) {
                *x += i64::from(n) * i64::from(m);
            }
            if next == A {
                assert_eq!(s, DARK);
            }
        }
        assert_eq!(mass, SCALE);
        let u = s.light();
        for (j, x) in means.iter().enumerate() {
            assert_eq!(
                *x * 4,
                i64::from(u[(j + 3) % 4] + 2 * u[j] + u[(j + 1) % 4]) * SCALE as i64
            );
        }
    }
    assert_eq!(ways, 12870);
    assert_eq!(Ratio::new(light, 64 * ways), Ratio(1, 5));
}

#[test]
fn an_unbroken_movie_can_match_the_slot_preserving_world() {
    let chain = Ring::default();
    let mut mirror = Mirror::cold().step();
    for j in 0..=8usize {
        let goal = if j % 2 == 0 { DARK } else { A };
        assert_eq!(mirror.field(), goal);
        mirror = mirror.step();
        assert_eq!(
            chain.mimic(Eye::Frame, j).unwrap(),
            Ratio(1, 1296u128.pow(j.div_ceil(2) as u32))
        );
        assert_eq!(
            chain.mimic(Eye::Energy, j).unwrap(),
            Ratio(1, 648u128.pow(j.div_ceil(2) as u32))
        );
    }
    assert_eq!(chain.mimic(Eye::Site, 1), Ok(Ratio(1, 24)));
    assert_eq!(chain.mimic(Eye::Intensity, 1), Ok(Ratio(1, 12)));
    assert_eq!(chain.mimic(Eye::Site, 3), Ok(Ratio(34991, 35831808)));
    assert_eq!(
        chain.mimic(Eye::Intensity, 5),
        Ok(Ratio(281862229, 2229025112064))
    );
    assert!(chain.mimic(Eye::Site, 9).is_err());
}

#[test]
fn energy_of_the_mean_misses_the_energy_in_fluctuations() {
    let chain = Ring::default();
    let mut law = chain.at(DARK).unwrap();
    for i in 1..=8 {
        chain.advance(&mut law, |_| true).unwrap();
        assert_eq!(law.total(), Ratio(1, 1));
        assert!(chain.light_share(&law).value() <= Refinement::new(4, 1).unwrap().uniform_bound);
        if i == 1 {
            assert_eq!(chain.light_share(&law), Ratio(5, 24));
        }
        for (&s, &w) in chain.states().iter().zip(law.weights()) {
            let k = chain.states().binary_search(&s.inverted()).unwrap();
            assert_eq!(law.weights()[k], w);
        }
    }
    assert!(chain.advance(&mut law, |_| true).is_err());
    let base = Refinement::new(4, 1).unwrap();
    assert!((10f64.powf(base.log10_cycle) - 12870.).abs() < 1e-9);
    assert!((10f64.powf(-base.log10_match) - 1296.).abs() < 1e-9);
    assert!(Refinement::new(3, 1).is_err());
    assert!(Refinement::new(4, 0).is_err());
}
