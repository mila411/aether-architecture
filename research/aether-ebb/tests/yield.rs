#![forbid(unsafe_code)]
use aether_ebb::{
    mill,
    preparation::{fork, pair, waves},
    Field,
};
use std::f64::consts::TAU;

fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-10, "{x} vs {y}");
}
#[test]
fn two_disjoint_pulses_can_act_only_on_contact() {
    for d in [0., 0.25, 0.5, 1., 1.25, 4. / 3., 2., 5.5, 6.] {
        let u = pair(d).unwrap();
        let a = 2. + d / 2.;
        let t = a * a / 2. - 1.;
        let g = 1.5;
        let mut spent = 0.;
        let y = mill(u, g, |e| {
            assert!(e.start >= t - 1e-12);
            spent += e.amount;
        })
        .unwrap();
        near(y.work, spent);
        near(y.work + y.heat, 2. / 3.);
        near(y.peak, 1f64.max(4. / a));
        let z = g * a / 4.;
        if d < 4. / 3. {
            near(y.first.unwrap(), t);
            near(y.last.unwrap(), 2. * a / g - 1.);
            near(y.work, 4. / (3. * a) * (1. - z).powi(2) * (1. + 2. * z));
        } else {
            assert_eq!((y.first, y.last, y.work), (None, None, 0.));
        }
    }
}
#[test]
fn the_same_probe_moves_the_load_for_only_one_history() {
    for age in [0., 0.05, 0.1, 0.375] {
        let mut totals = vec![];
        for sign in [-1., 1.] {
            let (old, new) = waves(128, sign, age).unwrap();
            let sum = old.iter().zip(&new).map(|(a, b)| a + b).collect::<Vec<_>>();
            let field = |v: &[f64]| Field::through(TAU, v).unwrap();
            let u = field(&sum);
            totals.push(u.energy());
            near(u.energy(), field(&old).energy() + field(&new).energy());
            for v in [&old, &new] {
                assert_eq!(mill(field(v), 3.25, |_| {}).unwrap().work, 0.);
            }
            let y = mill(u, 3.25, |_| {}).unwrap();
            assert_eq!(y.work > 0., sign < 0. && age < 0.3);
            if sign < 0. && age == 0. {
                assert!((y.work - 0.14712842893658).abs() < 0.002);
            }
        }
        near(totals[0], totals[1]);
    }
}
#[test]
fn no_threshold_crossing_can_outlive_the_available_climb() {
    for u in [
        pair(0.5).unwrap(),
        fork(0.25).unwrap(),
        Field::through(6., &[1., -2., 0., 1., 3., -1., 0., -2.]).unwrap(),
    ] {
        for g in [0.1, 0.55, 0.9, 1.25, 1.7, 2.75, 3.25] {
            let y = mill(u.clone(), g, |p| assert!(p.end <= u.period() / g + 1e-10)).unwrap();
            near(y.work + y.heat, u.energy());
            assert!(y.heat > 0.);
        }
        for g in [f64::NAN, 0., -1., f64::INFINITY] {
            assert!(mill(u.clone(), g, |_| {}).is_err());
        }
    }
}
