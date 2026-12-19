use aether_optics::{LabForce, Material, MovingPlane, Plane, PointForce, Wind, C};

fn close(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() <= eps, "{a} vs {b} ± {eps}");
}

#[test]
fn no_wind_at_lattice_sites_is_exactly_the_original_plane() {
    let b = Material::new(1.6, 0.7).unwrap();
    let grid = || {
        Plane::from_fn(
            15,
            19,
            |x, y| if x + y >= 15 { b } else { Material::REFERENCE },
        )
        .unwrap()
    };
    let mut rest = grid();
    let mut lab = MovingPlane::new(grid(), Wind::STILL);
    for t in 0..50 {
        let value = (t as f64 * 0.2).sin();
        rest.advance(&[PointForce { x: 7, y: 5, value }]).unwrap();
        lab.advance(&[LabForce {
            x: 7.,
            y: 5.,
            value,
        }])
        .unwrap();
        for y in 0..19 {
            for x in 0..15 {
                assert_eq!(lab.at(x as f64, y as f64), rest.at(x, y));
            }
        }
    }
}

#[test]
fn a_moving_interface_passes_an_observer_and_transports_the_internal_energy() {
    let b = Material::new(2.25, 1.).unwrap();
    let grid =
        || Plane::from_fn(45, 35, |x, _| if x < 20 { Material::REFERENCE } else { b }).unwrap();
    let mut rest = grid();
    let mut lab = MovingPlane::new(grid(), Wind::new(0.25, -0.125).unwrap());
    assert_eq!(lab.at(22., 16.).unwrap().material, b);
    rest.advance(&[PointForce {
        x: 15,
        y: 16,
        value: 1.,
    }])
    .unwrap();
    lab.advance(&[LabForce {
        x: 15.,
        y: 16.,
        value: 1.,
    }])
    .unwrap();
    let initial = rest.energy();
    for _ in 1..24 {
        rest.advance(&[]).unwrap();
        lab.advance(&[]).unwrap();
        close(lab.comoving().energy(), initial, 1e-12);
    }
    assert_eq!(lab.offset(), [4., -2.]);
    assert_eq!(lab.at(22., 16.).unwrap().material, Material::REFERENCE);
    for y in 0..35 {
        for x in 0..45 {
            assert_eq!(lab.at(x as f64 + 4., y as f64 - 2.), rest.at(x, y));
        }
    }
    assert!(lab.at(0., 0.).is_none());
}

#[test]
fn a_fixed_emitter_pushes_different_masses_as_they_move_past() {
    let mut lab = MovingPlane::new(
        Plane::new(13, 13).unwrap(),
        Wind::new(0.375, -0.75).unwrap(),
    );
    lab.advance(&[]).unwrap();
    assert_eq!(lab.offset(), [0.25, -0.5]);
    lab.advance(&[LabForce {
        x: 6.,
        y: 6.,
        value: 1.,
    }])
    .unwrap();
    let dt2 = Plane::COURANT.powi(2);
    for y in [6, 7] {
        close(
            lab.comoving().at(5, y).unwrap().displacement,
            dt2 / 8.,
            1e-15,
        );
        close(
            lab.comoving().at(6, y).unwrap().displacement,
            dt2 * 3. / 8.,
            1e-15,
        );
    }
    let [dx, dy] = lab.offset();
    let probe = lab.at(5.75 + dx, 6.5 + dy).unwrap();
    close(probe.displacement, dt2 * 5. / 16., 1e-15);
}

#[test]
fn moving_plane_validates_every_source_before_changing_state() {
    let mut lab = MovingPlane::new(Plane::new(5, 7).unwrap(), Wind::new(-0.5, 0.).unwrap());
    let valid = LabForce {
        x: 2.,
        y: 2.,
        value: 1.,
    };
    for (x, y, value) in [
        (0.9, 2., 1.),
        (-0.5, 3., 1.),
        (4.1, 1., 1.),
        (0., 7., 1.),
        (1., f64::NAN, 1.),
        (f64::INFINITY, 4., 0.),
        (1., 1., f64::NAN),
    ] {
        assert!(lab.advance(&[valid, LabForce { x, y, value }]).is_err());
        assert_eq!(lab.comoving().tick(), 0);
        assert_eq!(lab.comoving().energy(), 0.);
    }
    assert!(lab.at(4.1, 2.).is_none());
    assert!(lab.at(f64::NAN, 1.).is_none());
    lab.advance(&[]).unwrap();
    assert_eq!(lab.comoving().energy(), 0.);
}

#[test]
fn group_velocity_hits_the_stationary_target_and_phase_is_constant_along_the_ray() {
    for (m, w) in [
        (Material::REFERENCE, Wind::new(0.6, 0.).unwrap()),
        (
            Material::new(2.25, 1.).unwrap(),
            Wind::new(-0.22, 0.37).unwrap(),
        ),
        (
            Material::new(2., 2.).unwrap(),
            Wind::new(0.02, -0.008).unwrap(),
        ),
    ] {
        for i in 0..41 {
            let (s, c) = (i as f64 * 0.19).sin_cos();
            let d = [7. * c, 7. * s];
            let f = w.flight(m, d).unwrap();
            let [nx, ny] = f.normal;
            let [wx, wy] = w.components();
            close(nx.hypot(ny), 1., 2e-15);
            close((wx + m.speed() * nx) * C * f.seconds, d[0], 2e-14);
            close((wy + m.speed() * ny) * C * f.seconds, d[1], 2e-14);
            close(f.phase_speed, m.speed() + wx * nx + wy * ny, 2e-15);
            close(
                (nx * d[0] + ny * d[1]) / f.phase_speed,
                C * f.seconds,
                3e-14,
            );
        }
    }
    let cross = Wind::new(0.6, 0.)
        .unwrap()
        .flight(Material::REFERENCE, [0., 1.])
        .unwrap();
    close(cross.normal[0], -0.6, 1e-15);
    close(cross.normal[1], 0.8, 1e-15);
    close(cross.phase_speed, 0.64, 1e-15);
}

#[test]
fn unreachable_and_undefined_legs_are_rejected() {
    assert!(Wind::new(0., f64::NAN).is_err());
    assert!(Wind::new(f64::NEG_INFINITY, 0.).is_err());
    for d in [[0., 0.], [f64::NAN, 0.], [0., f64::INFINITY]] {
        assert!(Wind::STILL.flight(Material::REFERENCE, d).is_err());
    }
    let fast = Wind::new(0., 0.75).unwrap();
    assert!(fast
        .flight(Material::new(2.25, 1.).unwrap(), [0., -1.])
        .is_err());
    let almost = Wind::new(1. - 1e-10, 0.).unwrap();
    for sign in [-1., 1.] {
        let leg = almost.flight(Material::REFERENCE, [sign, 0.]).unwrap();
        close(leg.seconds * C * (1. + almost.speed() * sign), 1., 1e-14);
    }
}

// A stationary line source illuminates a material boundary moving to the
// right. Two stationary receivers record the incident, reflected and
// transmitted waveforms. Differentiate the displacements at the receivers,
// then find the strongest frequency in each packet.
#[test]
fn a_moving_boundary_changes_the_reflected_and_transmitted_frequencies() {
    use std::f64::consts::{PI, TAU};
    let w = 0.125;
    let ppw = 16;
    let period = ppw as f64;
    let ticks = 17 * ppw * 3 / 2;
    let source = ticks / 2 + 3 + 3 * ppw;
    let width = source + 8 * ppw + ticks / 2 + 3;
    // A broad sine profile matches the fixed side walls. The transverse
    // wave number is 1/12 of the nominal incident wave number.
    let height = ppw * 6 + 1;
    let dense = Material::new(2.25, 1.).unwrap();
    let grid = Plane::from_fn(width, height, |x, _| {
        if x < source + 4 * ppw {
            Material::REFERENCE
        } else {
            dense
        }
    })
    .unwrap();
    let dt = grid.time_step() / period;
    let mut field = MovingPlane::new(grid, Wind::new(w, 0.).unwrap());
    let mut line: Vec<_> = (1..height - 1)
        .map(|y| LabForce {
            x: source as f64,
            y: y as f64,
            value: 0.,
        })
        .collect();
    let mut records = [Vec::new(), Vec::new()];
    let mut prev = [0.; 2];
    for k in 0..ticks {
        let t = k as f64 * dt;
        for (i, dx) in [ppw, 8 * ppw].into_iter().enumerate() {
            let sample = field
                .at((source + dx) as f64, (height / 2) as f64)
                .unwrap()
                .displacement;
            records[i].push(sample - prev[i]);
            prev[i] = sample;
        }
        if t < 6. {
            let pulse = (PI * t / 6.).sin().powi(4) * (TAU * t).cos();
            for f in &mut line {
                f.value = pulse * (PI * f.y / (height - 1) as f64).sin();
            }
            field.advance(&line).unwrap();
        } else {
            field.advance(&[]).unwrap();
        }
    }
    // Scan the full band up to Nyquist and refine the spectral maximum
    // with a local quadratic fit. A zero-crossing count also sees weak
    // fast ringing from the grid at the end of the reflected packet.
    let frequency = |samples: &[f64]| {
        let power = |f: f64| {
            let (s, c) = (TAU * dt * f).sin_cos();
            let (mut a, mut b) = (0., 0.);
            for x in samples {
                (a, b) = (c * a - s * b + x, s * a + c * b);
            }
            a * a + b * b
        };
        let step = 1. / 64.;
        let peak = (0..=(0.5 / (dt * step)) as usize)
            .map(|i| {
                let f = i as f64 * step;
                (f, power(f))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let (f, m) = peak;
        let (l, r) = (power(f - step), power(f + step));
        f + 0.5 * step * (l - r) / (l - 2. * m + r)
    };
    // The source is on for six periods. At the near receiver the two
    // packets are separated at t = 7. The far one sees transmission only.
    let (inc, back) = records[0].split_at((7. / dt) as usize);
    let ratio = [frequency(inc), frequency(back), frequency(&records[1])];
    println!("incident, reflected, transmitted frequencies relative to source {ratio:?}");
    // Frequency is continuous at the interface in its own rest frame.
    // Compare against normal incidence in the continuum, allowing for
    // finite transverse extent, bandwidth and numerical dispersion.
    close(ratio[0], 1., 0.003);
    close(ratio[1], (1. - w) / (1. + w), 0.003);
    close(ratio[2], (1. + w / dense.speed()) / (1. + w), 0.003);
}

// The 1887 Supplement (p. 342) first works out the wavefront tilt at a
// single 45° mirror, then proposes repeated pairs of parallel mirrors.
#[test]
fn supplement_tilt_and_two_successive_parallel_reflections() {
    use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, SQRT_2};
    let incident = [FRAC_1_SQRT_2; 2];
    for h in [-0.1_f64, -1e-4, 0., 1e-4, 0.1] {
        let wind = Wind::new(-h, 0.).unwrap();
        let a = wind
            .reflect(Material::REFERENCE, incident, [1., 0.])
            .unwrap();
        let theta = a.normal[1].atan2(-a.normal[0]) - FRAC_PI_4;
        let r = SQRT_2 * h;
        let geometric = 2. * (r / (2. - r)).atan();
        close(theta, geometric, 5e-16);
        close(theta, r + r * r / 2., h.abs().powi(3) + 5e-16);
        // Carry the actual new wavefront to the second surface.
        let b = wind
            .reflect(Material::REFERENCE, a.normal, [-1., 0.])
            .unwrap();
        close(b.normal[0], incident[0], 1e-15);
        close(b.normal[1], incident[1], 1e-15);
        close(
            a.medium_frequency_ratio * b.medium_frequency_ratio,
            1.,
            1e-15,
        );
        if h == 1e-4 {
            println!("first tilt {theta:.12e} rad, second-order sum at fixed incidence {:.12e} rad, propagated pair {:.12e} rad", 2.*h*h, b.normal[1].atan2(b.normal[0])-FRAC_PI_4);
        }
    }
}

#[test]
fn a_lab_mirror_conserves_tangential_wave_number_and_lab_frequency() {
    let medium = Material::new(2.25, 1.).unwrap();
    let w = Wind::new(-0.12, 0.21).unwrap();
    let [wx, wy] = w.components();
    for i in 0..40 {
        let (y, x) = (i as f64 * 0.27).sin_cos();
        let [mx, my] = [0.6, 0.8];
        let reflected = w.reflect(medium, [x, y], [mx, my]).unwrap();
        let [rx, ry] = reflected.normal;
        let ratio = reflected.medium_frequency_ratio;
        close(rx.hypot(ry), 1., 1e-15);
        close(y * mx - x * my, ratio * (ry * mx - rx * my), 1e-15);
        close(
            medium.speed() + wx * x + wy * y,
            ratio * (medium.speed() + wx * rx + wy * ry),
            1e-15,
        );
    }
    for bad in [[0., 0.], [f64::NAN, 0.], [0., f64::INFINITY]] {
        assert!(w.reflect(medium, bad, [1., 0.]).is_err());
        assert!(w.reflect(medium, [1., 0.], bad).is_err());
    }
    assert!(Wind::STILL.reflect(medium, [0., 1.], [1., 0.]).is_err());
    assert!(Wind::new(1., 0.)
        .unwrap()
        .reflect(medium, [1., 0.], [1., 0.])
        .is_err());
}
