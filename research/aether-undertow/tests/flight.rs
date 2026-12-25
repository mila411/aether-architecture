#![forbid(unsafe_code)]
use aether_undertow::{Launch, Launch::*, Profile, Reading, Sheet};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 4e-13, "{a} and {b}");
}
fn same(a: Reading, b: Reading) {
    close(a.light, b.light);
    close(a.energy, b.energy);
    close(a.flux, b.flux);
    close(a.energy_flux, b.energy_flux);
}

#[test]
fn press_opens_a_second_future() {
    let a = A.profile();
    let b = B.profile();
    for p in [&a, &b] {
        close(p.energy(), 41. / 3.);
        assert_eq!(p.integral(), 0.);
        assert_eq!(p.optical(5.), 0.);
        close(p.optical(0.), p.energy());
        for i in 0..=97 {
            let x = 10. * (i as f64) / 97.;
            let at = p.read(x, 5.);
            close(at.light, 0.);
            close(at.internal(), 41. / 30.);
            let s = 1. / 16.;
            close(p.light(x, 5. + s), s * p.light(x + 5., s) / (5. + s));
        }
    }
    assert!(a.optical(2.5) > 0.);
    assert_eq!(a.distance(&b, 2.5), 0.);
    assert!(a.distance(&b, 4.) > 0.);
    assert_eq!(a.distance(&b, 5.), 0.);
    close(a.light(7., 5.5), 2. / 11.);
    close(b.light(7., 5.5), 21. / 88.);
    assert!(a.distance(&b, 5.5) > 0.);
    for i in 0..50 {
        let t = i as f64 / 7.;
        close(a.optical(t), b.optical(t));
        close(a.light(1.7, t), -b.light(6.7, t));
    }
}

#[test]
fn losing_the_compass_does_not_always_hide_the_split() {
    let p = P.profile();
    let q = Q.profile();
    close(p.energy(), 4. / 3.);
    close(q.energy(), 4. / 3.);
    assert_eq!(p.distance(&q, 4.), 0.);
    assert_eq!(p.optical(4.), 0.);
    assert_eq!(q.optical(6.), 0.);
    close(p.light(2., 6.), -1. / 6.);
    close(p.optical(6.), 23. / 540.);
}

#[test]
fn restart_has_no_access_to_a_cold_profile_or_age() {
    for p in Launch::ALL.map(Launch::profile).into_iter().chain([
        Profile::new(vec![-1., 1., 2., 3., -3.]).unwrap(),
        Profile::new(vec![2., 3.]).unwrap(),
    ]) {
        let old = Sheet::capture(&p);
        let sheet = Sheet::from_samples(old.samples().to_vec()).unwrap();
        for i in 0..37 {
            let x = (i as f64 - 4.) / 3.1;
            for j in 0..=19 {
                let c = j as f64 / 9.5 - 1.;
                close(sheet.at(x, c), p.at(x - p.half() * c));
            }
            for s in [-p.half(), -1., 0., 0.5, 1.6, 5.7, 12.] {
                let r = sheet.fly(x, s);
                same(r, p.read(x, p.half() + s));
                close(r.light, p.light(x, p.half() + s));
            }
        }
    }
}

#[test]
fn uniform_agitation_never_lights_the_stationary_control() {
    for p in Launch::ALL.map(Launch::profile) {
        let state = Sheet::capture(&p);
        for slot in 0..state.width() {
            let uniform = state.repeat_column(slot);
            for s in [0., 0.7, 3., 11., 100.] {
                let r = uniform.fly(2.3, s);
                close(r.light, 0.);
                close(r.energy, p.energy() / p.length());
            }
        }
    }
}

#[test]
fn transport_keeps_local_energy_and_signed_motion_accounts() {
    let h = 1e-5;
    for p in Launch::ALL.map(Launch::profile) {
        for t in [0.34, 1.75, 4.05, 6.21, 16.58] {
            let x = 1.618;
            let a = p.read(x, t - h);
            let b = p.read(x, t + h);
            let l = p.read(x - h, t);
            let r = p.read(x + h, t);
            assert!(((b.light - a.light + r.flux - l.flux) / (2. * h)).abs() < 2e-9);
            assert!(
                ((b.energy - a.energy + r.energy_flux - l.energy_flux) / (2. * h)).abs() < 2e-9
            );
            let u = p.light(x, t);
            let dt = (p.light(x, t + h) - p.light(x, t - h)) / (2. * h);
            let dx = (p.light(x + h, t) - p.light(x - h, t)) / (2. * h);
            assert!((p.at(x + t) - (u + t * (dt + dx))).abs() < 1e-8);
            assert!((p.at(x - t) - (u + t * (dt - dx))).abs() < 1e-8);
        }
    }
}

#[test]
fn independent_angular_integral_checks_arbitrary_velocity_knots() {
    for i in 0..243 {
        let p = Profile::new(
            (0..5)
                .map(|k| f64::from((i / 3_i32.pow(k)) % 3 - 1))
                .collect(),
        )
        .unwrap();
        for t in [1e-12, 0.12, 0.25, 1.41, 2.5, 7.03, 13.2] {
            for x in [-4., -1.1, 0., 1.05, 1.99, 3.16, 4.999, 10.] {
                let r = p.read(x, t);
                close(r.light, p.light(x, t));
                assert!(r.internal() >= -5e-14);
            }
        }
    }
}

#[test]
fn an_angular_comb_supplies_its_own_return_date() {
    for p in Launch::ALL.map(Launch::profile) {
        for n in 1..=33 {
            for i in 0..=17 {
                let x = i as f64 / 7.;
                let t = n as f64 * p.half();
                close(
                    p.comb(x, t, n),
                    p.at(x + if n % 2 == 0 { p.half() } else { 0. }),
                );
                assert_eq!(p.light(x, t), 0.);
                close(p.comb(x, 2. * t, n), p.at(x));
            }
        }
    }
}

#[test]
fn malformed_sheets_are_not_worlds() {
    assert!(Profile::new(vec![0.]).is_err());
    assert!(Profile::new(vec![0., f64::NAN]).is_err());
    assert!(Sheet::from_samples(vec![0.; 9]).is_err());
    assert!(Sheet::from_samples(vec![f64::INFINITY; 12]).is_err());
    assert!(Sheet::from_samples(vec![]).is_err());
}

#[test]
fn all_balanced_orders_of_eight_unit_hats_pass_the_local_comparison() {
    let s = S.profile();
    let mut seen = 0;
    for mask in 0_u32..256 {
        if mask.count_ones() != 4 {
            continue;
        }
        let p = Profile::new(
            (0..8)
                .flat_map(|i| [0., if mask & (1 << i) == 0 { 1. } else { -1. }])
                .collect(),
        )
        .unwrap();
        for h in [0.125, 0.25, 0.375, 0.5] {
            close(
                p.gap_after_dark(&s, h).unwrap(),
                p.optical(8. + h) - s.optical(8. + h),
            );
        }
        seen += 1;
    }
    assert_eq!(seen, 70);
    let d = D.profile();
    for k in 1..=54 {
        let h = 2f64.powi(-k);
        let val = d.gap_after_dark(&s, h).unwrap();
        assert!(val > 0. && val == -s.gap_after_dark(&d, h).unwrap())
    }
    assert!(d.gap_after_dark(&s, 1e-130).is_err());
    assert!(d.gap_after_dark(&s, 0.51).is_err());
    assert!(A.profile().gap_after_dark(&B.profile(), 0.1).is_err());
    assert!(s.gap_after_dark(&A.profile(), 0.25).is_err());
    let a = Profile::new(vec![1., 1., -1., -1.]).unwrap();
    let b = Profile::new(vec![1., -1., 1., -1.]).unwrap();
    assert!(a.gap_after_dark(&b, 0.25).is_err())
}

// A negative distance of one ulp can round to the length on reduction
// modulo the period. This must not create an extra period's integral.
#[test]
fn an_offset_launch_crossing_the_seam_does_not_gain_a_turn() {
    for p in [
        Profile::new(vec![1.; 4]).unwrap(),
        Profile::new(vec![0., 2., 3., 1., -2.]).unwrap(),
    ] {
        for t in [0.25_f64, 0.5, 1., 1.5, 3.5] {
            for d in [-1_i64, 0, 1] {
                let x = f64::from_bits(t.to_bits().wrapping_add_signed(d));
                close(p.light(x, t), p.read(x, t).light);
            }
        }
    }
}
