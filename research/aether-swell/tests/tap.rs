use aether_swell::{
    loop_line::{
        incident,
        Shape::{Double, Single},
        CONTRAST as C,
    },
    tap::{Tap::*, Train},
};
use std::f64::consts::TAU;
#[test]
fn comparison_spends_motion_and_rate_matches_a_direct_convolution() {
    for tap in [Proportional, Quartic, Calibrated, Mixed] {
        for shape in [Single, Double] {
            let tau = 2.;
            let offset = 1.3;
            let t = 5.1;
            let c = -C;
            let train = Train::new(shape, c, tap, 0.2, tau).unwrap();
            let z = train.cold(offset, t).unwrap();
            let mut sums = [0.; 4];
            let n = 4096;
            for i in 0..=n {
                let x = t * f64::from(i) / f64::from(n);
                let w = if i == 0 || i == n {
                    1.
                } else if i % 2 == 1 {
                    4.
                } else {
                    2.
                };
                let v = incident(shape, c, x + offset).unwrap();
                let p = tap.ports(v, 0.2).unwrap();
                assert_eq!(p.absorbed, tap.ports(v.map(|x| -x), 0.2).unwrap().absorbed);
                let kernel = ((x - t) / tau).exp();
                let row = [
                    p.incident,
                    p.through,
                    p.absorbed[0] * kernel,
                    p.absorbed[1] * kernel,
                ];
                for (s, y) in sums.iter_mut().zip(row) {
                    *s += w * y * t / (3. * f64::from(n))
                }
            }
            for (x, y) in sums
                .into_iter()
                .zip([z.incident, z.through, z.stored[0], z.stored[1]])
            {
                assert!((x - y).abs() < 1e-9, "{tap:?} {x} {y}");
            }
            assert!(z.radiated.iter().all(|x| *x >= 0.));
            assert!(
                (z.incident
                    - z.through
                    - z.stored.iter().sum::<f64>()
                    - z.radiated.iter().sum::<f64>())
                .abs()
                    < 1e-11
            );
        }
    }
}

#[test]
fn a_nonlinear_reader_distinguishes_the_family_without_a_phase_reference() {
    for c in [C, -C] {
        for shape in [Single, Double] {
            let expected = if shape == Single { 0. } else { c * 2. / 3. };
            for tap in [Proportional, Quartic, Mixed] {
                let t = Train::new(shape, c, tap, 1., 256.).unwrap();
                let [r, l] = t.mean();
                let gap = if tap == Quartic { expected } else { 0. };
                assert!((r - l - gap).abs() < 1e-12);
                for i in 0..128 {
                    let phase = f64::from(i) * TAU / 128.;
                    let z = t.cold(phase, 512. + phase * 100.).unwrap();
                    assert_eq!(z.gap().abs() > 0.125, gap != 0.);
                }
            }
        }
    }
    // Out of family, both preparations have one peak at c=0.20.
    let t = Train::new(Double, 0.20, Quartic, 1., 256.).unwrap();
    let [r, l] = t.mean();
    assert!(r - l > 0.125);
}

#[test]
fn a_tuned_contact_can_see_the_difference_on_a_fraction_of_the_first_pass() {
    for shape in [Single, Double] {
        for c in [C, -C] {
            for fraction in [0., 0.05, 1.] {
                let t = Train::new(shape, c, Calibrated, fraction, 1.).unwrap();
                for j in 0..128 {
                    let start = f64::from(j) * TAU / 128.;
                    let z = t.cold(start, 0.4).unwrap();
                    if fraction == 0. {
                        assert_eq!(z.gap(), 0.)
                    } else {
                        assert_eq!(z.gap() > 0., shape == Double);
                        assert!(z.gap().abs() > 1e-4);
                        assert!(z.through < z.incident);
                    }
                }
            }
        }
    }
    assert!(Train::new(Double, 0.38, Calibrated, 1., 1.).is_err());
    assert!(Train::new(Double, 0.38, Quartic, 1., 0.).is_err());
    assert!(Quartic.ports([1., f64::NAN], 0.5).is_err());
}
