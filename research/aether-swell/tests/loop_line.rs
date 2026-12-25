use aether_swell::loop_line::{
    Loop,
    Shape::{Double, Single},
    CONTRAST as C,
};
use std::f64::consts::TAU;
fn p(v: [f64; 2]) -> f64 {
    v[0] * v[0] + v[1] * v[1]
}

#[test]
fn a_mass_sees_the_same_lit_world_even_after_all_these_returns() {
    let waves = Loop::new(12).unwrap();
    let mut max = 0_f64;
    for i in 0..=12 * 200 {
        let t = i as f64 * TAU / 200.;
        let a = waves.at(Single, C, t).unwrap();
        let b = waves.at(Double, C, t).unwrap();
        assert_eq!(a.velocity, b.velocity);
        assert_eq!(a.acceleration, b.acceleration);
        for (shape, z) in [(Single, a), (Double, b)] {
            assert!((p(z.incoming) - p(z.outgoing) - z.transfer()).abs() < 8e-14);
            assert!(z.incoming.iter().all(|&v| v >= Loop::floor(C).unwrap()));
            let mirror = waves.at(shape, -C, t).unwrap();
            assert_eq!(mirror.incoming, [z.incoming[1], z.incoming[0]]);
            if i < 12 * 200 {
                let v = waves.at(shape, C, t + TAU).unwrap();
                for k in 0..2 {
                    max = max.max((z.outgoing[k] - v.incoming[k]).abs())
                }
            }
        }
    }
    println!("return residual {max}");
    assert!(max < 2e-11);
    assert!(Loop::floor(C).unwrap() > 0.74);
    assert!(Loop::floor(0.875).unwrap() > 0.);
    assert!(waves.at(Single, C, -1.).is_err());
    assert!(Loop::new(13).is_err())
}

#[test]
fn integrate_the_whole_string_and_body_independently() {
    let waves = Loop::new(6).unwrap();
    for shape in [Single, Double] {
        for t in [0., 1., 5., 8., 23., 31.] {
            let body = waves.at(shape, C, t).unwrap();
            let seam = t % TAU;
            let mut sum = 0.;
            let mut breaks = [0., seam, TAU - seam, TAU];
            breaks.sort_by(f64::total_cmp);
            // Split at both images of the initial data seam. The bead
            // has distinct one-sided strains at the ends of this integral.
            for ab in breaks.windows(2) {
                let n = 2048;
                let step = (ab[1] - ab[0]) / f64::from(n);
                for j in 0..=n {
                    let x = if j == n {
                        ab[1]
                    } else {
                        ab[0] + step * f64::from(j)
                    };
                    let w = if j == 0 || j == n {
                        1.
                    } else if j % 2 == 1 {
                        4.
                    } else {
                        2.
                    };
                    sum += w * p(waves.inside(shape, C, t, x).unwrap()) * step / 3.;
                }
            }
            let error = sum + body.kinetic() - Loop::initial_energy(C).unwrap();
            assert!(error.abs() < 3e-10, "{t} {error}")
        }
    }
}

#[test]
fn a_single_displaced_probe_breaks_the_symmetry_but_a_centered_pair_can_lose_it() {
    let waves = Loop::new(3).unwrap();
    for x in [0., 0.05, TAU / 8., TAU / 4., 1.7] {
        let mut ms = 0.;
        for i in 0..64 {
            let t = TAU * (2. + f64::from(i) / 64.);
            let delta = |at| {
                let velocity = |shape| waves.inside(shape, C, t, at).unwrap().iter().sum::<f64>();
                velocity(Single) - velocity(Double)
            };
            let diff = delta(x);
            assert!((diff + delta(TAU - x)).abs() < 1e-12);
            ms += diff * diff / 64.;
        }
        assert!((ms - 4. * C * C * (2. * x).sin().powi(2)).abs() < 1e-12);
    }
}
