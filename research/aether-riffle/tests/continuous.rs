#![forbid(unsafe_code)]
use aether_riffle::continuous::{turns, Streams};
use std::f64::consts::PI;

#[test]
fn mixing_from_birth_can_prevent_the_zero() {
    for rate in [0., 0.25, 0.5, 1., 1.9, 1.99, 1.999] {
        let gas = Streams::new(rate).unwrap();
        let (dark, next) = gas.crossing().unwrap();
        let a = gas.cold(dark).unwrap();
        let b = gas.cold(next).unwrap();
        assert!(a.light.abs() < 1e-14);
        assert!((a.flux - (-rate * dark / 2.).exp()).abs() < 1e-14);
        assert!(b.flux.abs() < 1e-14);
        assert!((b.light + (-rate * next / 2.).exp()).abs() < 1e-14);
    }
    for rate in [2., 2.0000000001, 4., 5., 64., 128.] {
        let gas = Streams::new(rate).unwrap();
        assert!(gas.crossing().is_none());
        assert!(gas.cold(32.).unwrap().light > 0.);
    }
}

#[test]
fn keep_the_second_moment_even_when_the_first_stays_zero() {
    for rate in [0., 1., 1.9999, 2., 2.0001, 3., 4., 8., 128.] {
        let gas = Streams::new(rate).unwrap();
        for i in 0..=64 {
            let t = i as f64 / 4.;
            let blank = gas.dark(t, 0.).unwrap();
            assert_eq!((blank.light, blank.flux), (0., 0.));
            for state in [blank, gas.dark(t, 0.4).unwrap(), gas.cold(t).unwrap()] {
                let mut e = 0.;
                for j in 0..32 {
                    let a = state.densities(PI * j as f64 / 16.);
                    assert!(a[1] >= -1e-14);
                    e += a[2];
                }
                assert!((e - 8.).abs() < 2e-14);
            }
        }
    }
    assert!(Streams::new(f64::NAN).is_err());
    assert!(Streams::new(1.).unwrap().cold(-1.).is_err());
    assert!(Streams::new(2.).unwrap().dark(0., 1.2).is_err());
}
#[test]
fn full_redraw_at_each_encounter_is_not_redraw_only_at_darkness() {
    for h in [0.1, PI / 4., 1., 2.] {
        for i in 1..=8 {
            let t = i as f64 * h;
            assert_eq!(turns(true, 0., h, i).unwrap()[i], 0.);
            let f = turns(false, 0., h, i).unwrap()[i];
            assert!((f - (h.sin() / h).powi(i as i32)).abs() < 2e-15);
            let y = turns(false, 1., h, i).unwrap()[i];
            assert!((y - t.sin() / t).abs() < 2e-15);
        }
    }
    assert!(turns(false, 1.1, 1., 0).is_err());
}
