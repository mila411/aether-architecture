use aether_weft::elastic::{
    mode, perturbed, twin,
    Branch::{First, Second},
    B, G,
};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
#[test]
fn the_hidden_return_is_absent_even_when_the_whole_optical_movie_repeats() {
    assert!(G[0][0] - B * B * (1. / 1.5 + 1. / 1.75) > 0.);
    for t in 0..65 {
        let t = t as f64 * TAU / 16.;
        let mut energy = [0.; 2];
        for x in 0..32 {
            let x = x as f64 * TAU / 32.;
            for (i, w) in [First, Second].into_iter().enumerate() {
                let y = twin(w, x, t).unwrap();
                energy[i] += y.energy() / 32.;
                assert!((y.light() - twin(First, x, t + TAU).unwrap().light()).abs() < 1e-13);
            }
            assert_eq!(
                twin(First, x, 0.).unwrap().energy(),
                twin(Second, x, 0.).unwrap().energy()
            );
        }
        for e in energy {
            assert!((e - 0.75).abs() < 1e-13)
        }
    }
    assert_eq!(twin(First, 0., PI).unwrap().light(), 1.);
    let a = twin(First, 0., TAU).unwrap().energy();
    let b = twin(Second, 0., TAU).unwrap().energy();
    assert!((a - b - (1. - (3f64.sqrt() * PI).cos()) * FRAC_1_SQRT_2).abs() < 1e-14);
    assert!((a - b).abs() > 0.2);
}
#[test]
fn the_series_reproduces_both_branches_and_a_perturbation_separates_them() {
    for w in [First, Second] {
        for i in 0..=20 {
            let t = f64::from(i) / 20.;
            let mut p = [0.; 3];
            p[w.slot()] = 1.;
            let (a, b) = mode(0, t, p).unwrap();
            let (c, d) = mode(1, t, [0., FRAC_1_SQRT_2, FRAC_1_SQRT_2]).unwrap();
            let y = twin(w, 0., t).unwrap();
            for j in 0..3 {
                assert!((a[j] + c[j] - y.displacement[j]).abs() < 2e-14);
                assert!((b[j] + d[j] - y.velocity[j]).abs() < 2e-14);
            }
        }
    }
    for t in [0.02, 0.04, 0.08] {
        let a = perturbed(First, 0., t, 0.25).unwrap().light();
        let b = perturbed(Second, 0., t, 0.25).unwrap().light();
        assert!(((a - b) / t.powi(4) + B / 32.).abs() < 0.0002);
    }
}
#[test]
fn local_balance_including_the_coupling_terms() {
    let h = 0.00001;
    for x in [0.1, 1.4, 3.] {
        for t in [0.25, 0.55, 0.9] {
            for w in [First, Second] {
                let f = |z, s| perturbed(w, z, s, 0.25).unwrap();
                let power = f(x, t + h).energy() - f(x, t - h).energy();
                let through = f(x + h, t).flux() - f(x - h, t).flux();
                assert!(((power + through) / (2. * h)).abs() < 2e-9);
            }
        }
    }
    assert!(mode(2, 1.01, [0.; 3]).is_err());
    assert!(twin(First, 0., f64::NAN).is_err());
}
