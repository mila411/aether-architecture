#![forbid(unsafe_code)]
use aether_ebb::{Arc, Field};
fn near(x: f64, y: f64) {
    assert!((x - y).abs() <= 1e-10 * (1. + y.abs()), "{x} vs {y}");
}
#[test]
fn no_clock_in_a_uniform_field() {
    let u = Field::through(6., &[0.; 13]).unwrap();
    assert!(u.uniform());
    let e = u.flight().unwrap();
    assert!(e.next().unwrap().is_none());
    assert!(e.time_to(0, 1.).unwrap().is_none());
    assert_eq!(u, e.at(1234.).unwrap());
}
#[test]
fn the_first_focus_can_be_arbitrarily_late() {
    for k in [0, 1, 4, 16, 64, 240] {
        let a = 2f64.powi(-k);
        let x = Field::through(6., &[a, -a]).unwrap();
        let f = x.flight().unwrap();
        assert_eq!(f.duration(), Some(1.5 / a));
        assert_eq!(f.capacity(0), 0.);
        let y = f.next().unwrap().unwrap();
        assert_eq!(y.shocks(), 1);
        let e = y.flight().unwrap();
        assert_eq!(e.duration(), None);
        assert_eq!(e.capacity(0), a * a);
        assert_eq!(e.time_to(0, a * a).unwrap(), None);
        near(e.time_to(0, 0.75 * a * a).unwrap().unwrap(), 3. / a);
        near(e.at(3. / a).unwrap().energy() / (a * a), 0.25);
    }
}
#[test]
fn segmentation_and_uniform_drift_cannot_buy_a_fold() {
    for factor in [1, 2, 4, 32, 256] {
        for drift in [0., -2., 5.] {
            let samples = (0..4 * factor)
                .map(|i| drift + 1. - (i as f64 / factor as f64 - 2.).abs())
                .collect::<Vec<_>>();
            let a = Field::through(6., &samples).unwrap();
            assert_eq!(a.parts().len(), 2);
            let f = a.flight().unwrap();
            assert_eq!(f.duration(), Some(1.5));
            assert_eq!(f.next().unwrap().unwrap().flight().unwrap().capacity(0), 1.);
        }
    }
}
#[test]
fn bad_data_cannot_pass_for_silence() {
    assert!(Field::through(6., &[]).is_err());
    assert!(Field::through(6., &[1., f64::NAN]).is_err());
    assert!(Field::new(vec![Arc {
        start: 3.,
        finish: -3.,
        width: 1.
    }])
    .is_err());
    let x = Field::through(1., &[1., -1.]).unwrap();
    assert!(x.flight().unwrap().at(9.).is_err());
    assert!(x.flight().unwrap().time_to(1, f64::NAN).is_err());
}

#[test]
fn the_same_initial_extent_can_host_three_shocks_then_one() {
    let mut u = Field::through(6., &[1., -2., 0., 1., 3., -1., 0., -2.]).unwrap();
    let mut stages = vec![];
    let mut spent = 0.;
    loop {
        stages.push(u.shocks());
        let f = u.flight().unwrap();
        spent += (0..u.parts().len()).map(|i| f.capacity(i)).sum::<f64>();
        let Some(v) = f.next().unwrap() else { break };
        near(v.energy() + spent, 4.5);
        near(v.momentum(), 0.);
        near(v.period(), 6.);
        u = v;
    }
    assert_eq!(stages, [0, 1, 2, 3, 2, 2, 1]);
    near(spent, 4.5);
}

#[test]
fn two_lifelong_fans_or_two_that_will_meet() {
    use aether_ebb::preparation::fork;
    for k in 1..=55 {
        for sign in [-1., 1.] {
            let d = 2f64.powi(-k);
            let field = fork(sign * d).unwrap();
            let first = field.flight().unwrap();
            assert_eq!(first.duration(), Some(0.5));
            let pair = first.next().unwrap().unwrap();
            assert_eq!(pair.shocks(), 2);
            let waiting = pair.flight().unwrap();
            if k <= 51 {
                assert_eq!(waiting.duration(), Some(3. / d - 1.));
                let alone = waiting.next().unwrap().unwrap();
                assert_eq!(alone.shocks(), 1);
                near(alone.energy() / (d * d), 1.);
            } else {
                assert_eq!(field, fork(0.).unwrap());
                assert_eq!(waiting.duration(), None);
            }
        }
    }
}
#[test]
fn tied_minima_outlast_all_finite_observations() {
    for x in [
        [0., -1., 0., 1., -1., -1., -1., -1.],
        [0., -1., 0., 0., 0., -1., -1., -1.],
    ] {
        let mut u = Field::through(6., &x).unwrap();
        while let Some(v) = u.flight().unwrap().next().unwrap() {
            assert!(v.parts().len() < u.parts().len());
            u = v;
        }
        assert_eq!(u.shocks(), 2);
    }
}

#[test]
fn a_corner_can_outlive_the_precision_of_the_current_momentum() {
    // The two slopes are 1+d and 1. The zero at the smooth corner
    // moves with the boost, the mean faster by d/4.
    for k in [1, 10, 32, 50, 52] {
        for boost in [-1., 0.] {
            let d = 2f64.powi(-k);
            let u = Field::new(vec![
                Arc {
                    width: 1.,
                    start: boost,
                    finish: boost + 1. + d,
                },
                Arc {
                    width: 1.,
                    start: boost - 1.,
                    finish: boost,
                },
            ])
            .unwrap();
            let f = u.flight().unwrap();
            near(f.duration().unwrap() / (4. / d - 1. / (1. + d)), 1.);
            assert_eq!(f.kept(), &[0]);
        }
    }
}
#[test]
fn rounding_to_uniform_drift_is_not_a_rest_certificate() {
    let u = Field::new(vec![Arc {
        width: 1.,
        start: 1.,
        finish: 2.,
    }])
    .unwrap();
    assert!(u.flight().unwrap().at(1e50).is_err());
}
