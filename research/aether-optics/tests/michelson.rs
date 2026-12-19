use aether_optics::{ArmLaw, Detector, Field, Material, Michelson, Photon, Port, Wind, C};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

const FREE: Material = Material::REFERENCE;

fn close(x: f64, y: f64, tolerance: f64) {
    assert!((x - y).abs() <= tolerance, "{x} vs {y} ± {tolerance}");
}

fn historic() -> Michelson {
    Michelson::new(
        FREE,
        Wind::new(1e-4, 0.).unwrap(),
        11.,
        550e-9,
        ArmLaw::Rigid,
    )
    .unwrap()
}

#[test]
fn historical_prediction_is_the_change_after_turning_not_the_initial_order() {
    let mm = historic();
    let first = mm.observe(0.).unwrap();
    let turned = mm.observe(FRAC_PI_2).unwrap();
    close(first.a.outward.seconds * C / 11., 1. / 1.0001, 1e-15);
    close(first.a.inward.seconds * C / 11., 1. / 0.9999, 1e-15);
    close(
        first.b.seconds() * C / 11.,
        2. / (1. - 1e-8_f64).sqrt(),
        1e-15,
    );
    close(first.fringes, 0.2000000025, 5e-15);
    close(turned.fringes, -first.fringes, 1e-14);
    close(mm.quarter_turn(0.).unwrap(), 0.4, 1e-8);
    for j in 0..=16 {
        let theta = TAU * j as f64 / 16.;
        let reading = mm.observe(theta).unwrap();
        close(reading.fringes, 0.2 * (2. * theta).cos(), 3e-9);
        close(
            reading.fringes,
            mm.observe(theta + PI).unwrap().fringes,
            1e-14,
        );
    }
}

#[test]
fn speed_and_direction_follow_the_medium_and_not_an_absolute_axis() {
    let dense = Material::new(2.25, 1.).unwrap();
    let soft = Material::new(1., 4. / 9.).unwrap();
    let wind = Wind::new(1e-4, 0.).unwrap();
    for m in [dense, soft] {
        let mm = Michelson::new(m, wind, 11., 550e-9, ArmLaw::Rigid).unwrap();
        close(mm.quarter_turn(0.).unwrap(), 1.35, 5e-8);
        close(
            mm.observe(0.).unwrap().b.seconds() * C / 11.,
            2. / (m.speed().powi(2) - 1e-8).sqrt(),
            1e-14,
        );
    }
    let angle = 0.48_f64;
    let w = Wind::new(0.18 * angle.cos(), 0.18 * angle.sin()).unwrap();
    let forward = Michelson::new(dense, w, 3., 0.2, ArmLaw::Rigid).unwrap();
    let reverse =
        Michelson::new(dense, Wind::new(-0.18, 0.).unwrap(), 3., 0.2, ArmLaw::Rigid).unwrap();
    for i in 0..32 {
        let theta = i as f64 * TAU / 32.;
        let a = forward.observe(angle + theta).unwrap();
        let b = reverse.observe(theta).unwrap();
        close(a.fringes, b.fringes, 1e-14);
        close(a.a.outward.seconds * C, b.a.inward.seconds * C, 1e-14);
        close(a.b.inward.seconds * C, b.b.outward.seconds * C, 1e-14);
        close(a.delay_s * C, (a.a.seconds() - a.b.seconds()) * C, 2e-14);
    }
}

#[test]
fn parallel_deformation_is_a_control_on_geometry_only() {
    let w = Wind::new(0.6, 0.).unwrap();
    let rigid = Michelson::new(FREE, w, 1., 1., ArmLaw::Rigid).unwrap();
    let contracted = Michelson::new(FREE, w, 1., 1., ArmLaw::Contracted).unwrap();
    let r = rigid.observe(0.).unwrap();
    let k = contracted.observe(0.).unwrap();
    close(r.a.seconds() * C, 3.125, 2e-15);
    close(r.b.seconds() * C, 2.5, 2e-15);
    assert_eq!(k.a.mirror_m, [0.8, 0.]);
    close(k.a.seconds() * C, 2.5, 2e-15);
    for i in 0..32 {
        let theta = TAU * i as f64 / 32.;
        let m = contracted.observe(theta).unwrap();
        close(m.a.seconds() * C, m.b.seconds() * C, 3e-15);
        close(m.fringes, 0., 2e-15);
    }
    // Changing the transverse wave speed does not redefine the geometric
    // reference c₀ in the contraction law.
    let slower = Michelson::new(
        Material::new(1.21, 1.).unwrap(),
        w,
        1.,
        1.,
        ArmLaw::Contracted,
    )
    .unwrap();
    let m = slower.observe(0.).unwrap();
    assert!(m.fringes > 0.1);
    close(m.fringes, (m.a.seconds() - m.b.seconds()) * C, 5e-15);
}

#[test]
fn second_order_delay_survives_cancellation_and_invalid_parameters_fail() {
    let small = Michelson::new(FREE, Wind::new(1e-10, 0.).unwrap(), 1., 1., ArmLaw::Rigid).unwrap();
    close(small.quarter_turn(0.).unwrap(), 2e-20, 1e-34);
    for invalid in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(Michelson::new(FREE, Wind::STILL, invalid, 1., ArmLaw::Rigid).is_err());
        assert!(Michelson::new(FREE, Wind::STILL, 1., invalid, ArmLaw::Rigid).is_err());
    }
    assert!(Michelson::new(FREE, Wind::new(1., 0.).unwrap(), 1., 1., ArmLaw::Rigid).is_err());
    assert!(historic().observe(f64::NAN).is_err());
}

// Independent interference readout. Propagate the phases from the four
// leg times, recombine at a balanced splitter, and use the existing
// time-domain square-law detectors. No use of the stored fringe order.
#[test]
fn classical_detectors_and_monochromatic_single_photons_agree_on_port_weights() {
    let wavelength = 0.15;
    let m = Michelson::new(
        Material::new(2.25, 1.).unwrap(),
        Wind::new(0.19, -0.05).unwrap(),
        2.,
        wavelength,
        ArmLaw::Rigid,
    )
    .unwrap();
    for angle in [0., 0.1, FRAC_PI_4, FRAC_PI_2] {
        let obs = m.observe(angle).unwrap();
        for bias in [0., -0.25, 0.137] {
            let mut detectors = [0, 1].map(|_| Detector::new(64, None, 2.).unwrap());
            let mut measured = [0.; 2];
            for i in 0..64 {
                let t = i as f64 / 64.;
                let a = (TAU * (t - obs.a.seconds() * C / wavelength - bias)).cos();
                let b = (TAU * (t - obs.b.seconds() * C / wavelength)).cos();
                for (j, u) in [a + b, a - b].into_iter().enumerate() {
                    if let Some(gate) = detectors[j]
                        .observe(Field {
                            y: u / 2_f64.sqrt(),
                            z: 0.,
                        })
                        .unwrap()
                    {
                        measured[j] = gate.mean_square;
                    }
                }
            }
            let probabilities = Photon::MONOCHROMATIC.ports(&obs, bias).unwrap();
            close(measured[0], probabilities.bright, 6e-14);
            close(measured[1], probabilities.dark, 6e-14);
        }
    }
}

#[test]
fn a_single_fixed_port_can_hide_the_sign_but_quadrature_recovers_it() {
    let mut phase = [0.; 2];
    let mut counts = [0.; 2];
    let photon = Photon::MONOCHROMATIC;
    for (i, theta) in [0., FRAC_PI_2].into_iter().enumerate() {
        let obs = historic().observe(theta).unwrap();
        let zero = photon.ports(&obs, 0.).unwrap();
        let shifted = photon.ports(&obs, -0.25).unwrap();
        counts[i] = zero.bright;
        phase[i] = zero.phase_with(shifted).unwrap();
    }
    close(counts[0], counts[1], 1e-14);
    close(
        phase[0] - phase[1],
        historic().quarter_turn(0.).unwrap(),
        1e-14,
    );
}

#[test]
fn packet_arrival_densities_integrate_to_the_two_port_probabilities() {
    let obs = historic().observe(0.).unwrap();
    for photon in [
        Photon::gaussian(0.12).unwrap(),
        Photon::gaussian(1.).unwrap(),
        Photon::gaussian(0.3).unwrap().marked(),
    ] {
        for bias in [0., -0.25, 0.5] {
            let mut sum = [0.; 2];
            for i in -4000..4000 {
                let t = (i as f64 + 0.5) / 400.;
                let d = photon.densities(&obs, bias, t).unwrap();
                for j in 0..2 {
                    assert!(d[j] >= 0.);
                    sum[j] += d[j] / 400.;
                }
            }
            let p = photon.ports(&obs, bias).unwrap();
            close(sum[0], p.bright, 2e-13);
            close(sum[1], p.dark, 2e-13);
            close(sum[0] + sum[1], 1., 2e-13);
        }
    }
}

#[test]
fn one_click_per_trial_and_no_interference_with_which_path_information() {
    let obs = Michelson::new(FREE, Wind::STILL, 11., 550e-9, ArmLaw::Rigid)
        .unwrap()
        .observe(0.)
        .unwrap();
    let photon = Photon::gaussian(3.).unwrap();
    let p = photon.ports(&obs, 0.).unwrap();
    let q = photon.ports(&obs, 0.5).unwrap();
    for u in [0., 0.3, 1. - f64::EPSILON] {
        assert_eq!(p.detect(u).unwrap(), Port::Bright);
        assert_eq!(q.detect(u).unwrap(), Port::Dark);
    }
    for u in [-1., 1., f64::NAN] {
        assert!(p.detect(u).is_err());
    }
    for u in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(Photon::gaussian(u).is_err());
    }
    assert!(photon.ports(&obs, f64::NAN).is_err());
    assert!(photon.densities(&obs, 0., f64::NAN).is_err());
    assert!(Photon::MONOCHROMATIC.densities(&obs, 0., 0.).is_err());
    for m in [photon.marked(), Photon::gaussian(0.002).unwrap()] {
        let obs = historic().observe(0.).unwrap();
        let p = m.ports(&obs, 0.).unwrap();
        let q = m.ports(&obs, -0.25).unwrap();
        assert_eq!([p.bright, p.dark, q.bright, q.dark], [0.5; 4]);
        assert_eq!(p.phase_with(q), None);
    }
}

#[test]
fn the_time_resolved_port_depends_on_overlap_at_that_time() {
    let obs = historic().observe(0.).unwrap();
    let packet = Photon::gaussian(0.05).unwrap();
    // A phase plate balances the carrier. At the midpoint only the bright
    // port can click. In the wings the local visibility falls.
    let bias = -obs.fringes;
    let [b, d] = packet.densities(&obs, bias, 0.).unwrap();
    assert!(b > 0. && d == 0.);
    let [b, d] = packet.densities(&obs, bias, 0.3).unwrap();
    assert!((b - d).abs() < 2e-5 * (b + d));
    assert!(packet.click(&obs, 0., [0., 1., 0., 0.]).is_err());
    assert!(packet.click(&obs, 0., [0., 0., f64::NAN, 0.]).is_err());
    assert!(Photon::MONOCHROMATIC.click(&obs, 0., [0.; 4]).is_err());
}

// The reflection point comes from stationary travel time. Check it against
// independently matching wave phase at a plane, including the new normal
// of a deformed mirror. Also compare to the separate four flight times.
#[test]
fn plane_end_mirrors_return_the_wave_by_specular_reflection() {
    let w = Wind::new(0.28, -0.18).unwrap();
    let [wx, wy] = w.components();
    for medium in [
        FREE,
        Material::new(2.25, 1.).unwrap(),
        Material::new(1., 1.44).unwrap(),
    ] {
        for law in [ArmLaw::Rigid, ArmLaw::Contracted] {
            let mm = Michelson::new(medium, w, 3.5, 0.4, law).unwrap();
            for i in 0..31 {
                let theta = i as f64 * 0.34;
                let obs = mm.observe_planes(theta).unwrap();
                let points = mm.observe(theta).unwrap();
                close(
                    obs.fringes,
                    (obs.a.seconds() - obs.b.seconds()) * C / 0.4,
                    4e-14,
                );
                let (s, c) = theta.sin_cos();
                for (beam, center, [x, y]) in
                    [(obs.a, points.a, [c, s]), (obs.b, points.b, [-s, c])]
                {
                    // The normal is transformed by the inverse transpose.
                    let stretch = (1. - w.speed().powi(2)).sqrt();
                    let parallel = if law == ArmLaw::Contracted {
                        (wx * x + wy * y) / (stretch * (1. + stretch))
                    } else {
                        0.
                    };
                    let normal = [x + parallel * wx, y + parallel * wy];
                    close(
                        beam.mirror_m[0] * normal[0] + beam.mirror_m[1] * normal[1],
                        3.5,
                        3e-15,
                    );
                    let reflected = w.reflect(medium, beam.outward.normal, normal).unwrap();
                    close(reflected.normal[0], beam.inward.normal[0], 2e-15);
                    close(reflected.normal[1], beam.inward.normal[1], 2e-15);
                    close(
                        reflected.medium_frequency_ratio,
                        beam.outward.phase_speed / beam.inward.phase_speed,
                        2e-15,
                    );
                    assert!(beam.seconds() <= center.seconds() * (1. + 2e-15));
                }
            }
        }
    }
}

#[test]
fn oblique_wind_moves_the_spot_even_when_both_arms_are_balanced() {
    let mm = historic();
    let expected = mm.observe(FRAC_PI_4).unwrap();
    let plane = mm.observe_planes(FRAC_PI_4).unwrap();
    let [x, y] = plane.a.mirror_m;
    close(
        (x - expected.a.mirror_m[0]).hypot(y - expected.a.mirror_m[1]),
        55e-9,
        3e-15,
    );
    close(plane.fringes, 0., 1e-15);
    close(
        mm.observe_planes(0.).unwrap().fringes,
        mm.observe(0.).unwrap().fringes,
        1e-15,
    );
}
