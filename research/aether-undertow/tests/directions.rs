#![forbid(unsafe_code)]
use aether_undertow::{central_wave, compound_wave, Launch, Profile};

#[test]
fn central_distribution_preserves_energy_but_never_restores_a_lost_mode() {
    assert_eq!(central_wave(0.), 1.);
    for j in 1..10001 {
        let q = j as f64 / 100.;
        assert!(central_wave(q) > 0. && central_wave(q) < central_wave(q - 0.01))
    }
    for l in Launch::ALL {
        let p = l.profile();
        assert!((p.central_optical(0.) - p.energy()).abs() < 1e-13);
        let mut e = p.energy();
        for i in 1..=60 {
            let next = p.central_optical(i as f64 * 0.25);
            assert!(next > 0. && next < e);
            e = next;
        }
        for x in [0., 1.3, 3., 4.7] {
            for t in [0., 0.2, 2., 5., 11.25] {
                let r = p.read(x, t);
                assert!((r.light - p.moment(x, t, 0, 1)).abs() < 2e-14);
                assert!((r.flux - p.moment(x, t, 1, 1)).abs() < 2e-14);
                assert!((2. * r.energy - p.moment(x, t, 0, 2)).abs() < 2e-14);
            }
        }
    }
}

#[test]
fn the_order_of_a_dark_zero_can_exceed_the_observers_jet() {
    for m in 1..=12 {
        let t = m as f64;
        assert_eq!(compound_wave(t, 0, m), 1.);
        for k in 1..=11 {
            assert_eq!(compound_wave(t, k, m), 0.)
        }
        let s = 1. / 1024.;
        let ratio = compound_wave(t * (1. + s), 1, m) / (-s).powi(m as i32);
        assert!((ratio - 1.).abs() < 0.002 * t);
        let next = compound_wave(1.5 * t, 1, m);
        assert!((next - (-2. / (3. * std::f64::consts::PI)).powi(m as i32)).abs() < 1e-14)
    }
}

#[test]
fn two_full_local_movies_and_every_scalar_moment_can_hide_a_later_difference() {
    let mut a = vec![0.; 16];
    let mut b = a.clone();
    for (j, h) in [1., -1., -1., 1.].into_iter().enumerate() {
        let i = (8 + 3 + 2 * j) % 16;
        a[i] = h;
        b[i] = -h;
    }
    // Both get the same asymmetric background, outside the two fronts.
    for v in [&mut a, &mut b] {
        v[3] = 0.25;
        v[4] = -0.25
    }
    let (a, b) = (Profile::new(a).unwrap(), Profile::new(b).unwrap());
    for i in 0..33 {
        let t = 8. + i as f64 / 16.;
        for k in 0..=1 {
            for power in 1..=9 {
                assert!((a.moment(0., t, k, power) - b.moment(0., t, k, power)).abs() < 1e-13)
            }
        }
    }
    assert!((a.light(0., 11.) - b.light(0., 11.) - 1. / 22.).abs() < 1e-14);
    assert!((a.moment(0., 8., 2, 1) - b.moment(0., 8., 2, 1)).abs() > 0.01);
}

#[test]
fn enough_directions_are_quiet_only_on_the_sampled_dates() {
    for (p, q) in [(2, 3), (5, 7), (51, 32)] {
        let t = p as f64 / q as f64;
        assert_eq!(compound_wave(t, q, 1), 0.);
        assert!(compound_wave(t + 1e-5, q, 1).abs() > 1e-6);
    }
}
