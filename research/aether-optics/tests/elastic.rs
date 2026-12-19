use aether_optics::{ElasticSheet, Material, Wind};

const FREE: Material = Material::REFERENCE;
fn close(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() <= tol, "{x} ≠ {y} within {tol}");
}

#[test]
fn uniform_motion_is_a_solution_even_for_an_inhomogeneous_sheet() {
    let dense = Material::new(2.25, 1.3).unwrap();
    let mut sheet =
        ElasticSheet::<1>::from_fn(10, 7, 1., 0.125, |x, _| if x < 4 { FREE } else { dense })
            .unwrap();
    let origin = sheet.balance();
    close(origin.mass, 6. * (4. + 5. * 2.25), 1e-12);
    assert_eq!(origin.energy(), 0.);
    sheet.boost(Wind::new(0.25, -0.125).unwrap()).unwrap();
    let probe = [4.75, 2.25];
    assert_eq!(sheet.at(probe).unwrap().material, dense);
    for _ in 0..64 {
        sheet.advance().unwrap();
    }
    assert_eq!(sheet.at(probe).unwrap().material, FREE);
    assert_eq!(sheet.at(probe).unwrap().velocity, [0.25, -0.125]);
    assert_eq!(sheet.node_position(4, 2), Some([6., 1.]));
    assert_eq!(sheet.balance().strain, 0.);
    assert!(sheet.at([1., 1.]).is_none());
}

#[test]
fn local_impulse_drives_density_and_vorticity_then_momentum_is_conserved() {
    let mut sheet = ElasticSheet::<1>::uniform(11, 9, FREE, 0.08).unwrap();
    let point = [4.75, 4.125];
    let impulse = [0.25, -0.18];
    sheet.impulse(point, impulse, [0.]).unwrap();
    let after = sheet.at(point).unwrap();
    assert!(after.vorticity.abs() > 0.01);
    assert!(after.divergence.abs() > 0.01);
    assert_eq!(sheet.at([8., 3.]).unwrap().velocity, [0., 0.]);
    let mut varied = false;
    for _ in 0..160 {
        sheet.advance().unwrap();
        let b = sheet.balance();
        close(b.mass, 80., 1e-12);
        close(b.momentum[0], impulse[0], 2e-14);
        close(b.momentum[1], impulse[1], 2e-14);
        close(
            b.angular_momentum,
            point[0] * impulse[1] - point[1] * impulse[0],
            5e-14,
        );
        assert_eq!(b.optical, 0.);
        let state = sheet.at(point).unwrap();
        close(state.material.density() * state.area_ratio, 1., 1e-14);
        varied |= (state.area_ratio - 1.).abs() > 0.01;
    }
    assert!(varied);
    assert!(sheet.at([8., 3.]).unwrap().velocity[0].abs() > 1e-6);
}

#[test]
fn illumination_exchanges_energy_with_the_material_and_leaves_a_wake() {
    let mut sheet = ElasticSheet::<2>::uniform(13, 11, FREE, 0.005).unwrap();
    sheet.impulse([6., 5.], [0.; 2], [0.32, -0.24]).unwrap();
    let start = sheet.balance();
    close(start.energy(), 0.08, 1e-15);
    assert_eq!(start.kinetic, 0.);
    for _ in 0..500 {
        sheet.advance().unwrap();
    }
    let b = sheet.balance();
    println!("after 2.5 {b:?}");
    assert!(b.kinetic > 1e-6 && b.strain > 1e-6 && b.min_area_ratio < 0.999);
    let transfer = b.kinetic + b.strain;
    assert!(b.optical < start.optical);
    assert!((b.energy() - start.energy()).abs() < 0.01 * transfer);
    close(b.momentum[0], 0., 1e-15);
    close(b.momentum[1], 0., 1e-15);
    close(b.angular_momentum, 0., 1e-14);
    let [p, q] = sheet.at([8., 5.]).unwrap().light;
    close(q / p, -0.75, 1e-13);
    let extracted = sheet.absorb_light().unwrap();
    close(extracted, b.optical, 1e-14);
    let bare = sheet.balance();
    close(bare.energy(), b.energy() - extracted, 1e-14);
    assert_eq!(bare.optical, 0.);
    assert_eq!(bare.kinetic, b.kinetic);
    for _ in 0..7 {
        sheet.advance().unwrap();
    }
    assert_eq!(sheet.balance().optical, 0.);
    assert!(sheet.balance().kinetic > 1e-6);
}

#[test]
fn energy_error_decreases_quadratically_when_halving_time_step() {
    let run = |n| {
        let mut s = ElasticSheet::<1>::uniform(9, 7, FREE, 6. / n as f64).unwrap();
        s.impulse([4., 3.], [0.14, -0.05], [0.42]).unwrap();
        let start = s.balance().energy();
        let mut worst = 0_f64;
        for _ in 0..n {
            s.advance().unwrap();
            worst = worst.max((s.balance().energy() / start - 1.).abs());
        }
        worst
    };
    let [a, b, c] = [50, 100, 200].map(run);
    println!("peak relative energy errors {a:.7} {b:.7} {c:.7}");
    assert!((3.7..4.3).contains(&(a / b)) && (3.7..4.3).contains(&(b / c)) && c < 0.0015);
}

#[test]
fn invalid_steps_and_impulses_are_atomic() {
    for dt in [0., -0.1, 0.6, f64::NAN, f64::INFINITY] {
        assert!(ElasticSheet::<1>::uniform(8, 8, FREE, dt).is_err());
    }
    assert!(ElasticSheet::<1>::uniform(usize::MAX, 4, FREE, 0.1).is_err());
    assert!(ElasticSheet::<0>::uniform(4, 4, FREE, 0.1).is_err());
    let mut s = ElasticSheet::<1>::uniform(7, 7, FREE, 0.1).unwrap();
    assert!(s.impulse([-1., 2.], [1., 0.], [0.]).is_err());
    assert!(s.impulse([2., 1.], [1., f64::NAN], [0.]).is_err());
    assert!(s.impulse([2., 1.], [1., 0.], [f64::MAX]).is_err());
    assert!(s
        .pluck_profile(|[x, _]| [if x > 4. { f64::NAN } else { 0.1 }])
        .is_err());
    assert_eq!(s.at([3., 2.]).unwrap().light, [0.]);
    assert_eq!(s.balance().energy(), 0.);
    assert!(s.at([f64::NAN, 1.]).is_none());
    s.impulse([3., 3.], [20., 0.], [0.]).unwrap();
    let before = s.balance();
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 0);
    assert_eq!(s.balance(), before);
    s.impulse([3., 3.], [-20., 0.], [0.]).unwrap();
    s.advance().unwrap();
    assert_eq!(s.balance().energy(), 0.);
}

// Probe the linearized stencil with a cosine velocity mode. At the first
// tick v(dt)/v(0) = 1 − 2 dt² c² sin²(k/2). Infer c² without reading the
// code's stresses. Both material shear and light should have c² = G/ρ.
#[test]
fn small_disturbances_recover_longitudinal_shear_and_optical_wave_speeds() {
    let dt = 0.08;
    let k = std::f64::consts::FRAC_PI_2;
    let epsilon = 1e-5;
    for (m, lambda_ratio) in [(FREE, 1.), (Material::new(2.25, 1.5).unwrap(), 0.6)] {
        for axis in 0..3 {
            let mut sheet = ElasticSheet::<1>::from_fn(9, 9, lambda_ratio, dt, |_, _| m).unwrap();
            for y in 2..7 {
                for x in 2..7 {
                    let mut impulse = [0.; 3];
                    impulse[axis] = epsilon * m.density() * ((x as f64 - 4.) * k).cos();
                    sheet
                        .impulse([x as f64, y as f64], [impulse[0], impulse[1]], [impulse[2]])
                        .unwrap();
                }
            }
            sheet.advance().unwrap();
            let s = sheet.at(sheet.node_position(4, 4).unwrap()).unwrap();
            let velocity = [s.velocity[0], s.velocity[1], s.light_rate[0]][axis];
            let c2 = (1. - velocity / epsilon) / (2. * dt.powi(2) * (0.5 * k).sin().powi(2));
            let expected =
                m.shear_modulus() / m.density() * if axis == 0 { lambda_ratio + 2. } else { 1. };
            close(c2, expected, 2e-8);
        }
    }
}

#[test]
fn adding_a_uniform_velocity_translates_the_entire_deforming_solution() {
    let mut s = ElasticSheet::<1>::from_fn(9, 7, 1., 0.08, |x, _| {
        if x < 5 {
            FREE
        } else {
            Material::new(2., 1.2).unwrap()
        }
    })
    .unwrap();
    s.pluck([3.2, 3.5], [0.36]).unwrap();
    s.impulse([4., 4.], [0.04, -0.09], [0.]).unwrap();
    let mut translated = s.clone();
    translated.boost(Wind::new(0.12, -0.09).unwrap()).unwrap();
    for i in 1..=60 {
        s.advance().unwrap();
        translated.advance().unwrap();
        let t = i as f64 * s.time_step();
        let a = s.at([4.38, 3.25]).unwrap();
        let b = translated.at([4.38 + 0.12 * t, 3.25 - 0.09 * t]).unwrap();
        close(a.light[0], b.light[0], 1e-14);
        close(a.velocity[0] + 0.12, b.velocity[0], 1e-14);
        close(a.velocity[1] - 0.09, b.velocity[1], 1e-14);
        close(a.area_ratio, b.area_ratio, 1e-14);
        close(a.vorticity, b.vorticity, 1e-14);
    }
}

// A 180 degree turn by straight-line node motion has positive area at
// both ends but passes through a point halfway through the time step.
#[test]
fn an_inversion_between_positive_endpoints_does_not_commit() {
    let mut s = ElasticSheet::<1>::uniform(2, 2, FREE, 0.125).unwrap();
    for (point, mass) in [
        ([1., 0.], 1. / 3.),
        ([0., 1.], 1. / 3.),
        ([1., 1.], 1. / 6.),
    ] {
        s.impulse(point, point.map(|x| -16. * mass * x), [0.])
            .unwrap();
    }
    let initial = s.balance();
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 0);
    assert_eq!(initial, s.balance());
}

// A weak standing wave drives the material at twice its wavenumber.
// Compare with the continuum forced oscillator, independent of the mesh
// stencil. Keep slope, time in periods and probe phase fixed on refinement.
#[test]
fn smooth_light_drives_the_predicted_second_harmonic_under_grid_refinement() {
    use std::f64::consts::{FRAC_PI_4, TAU};
    let slope = 0.001;
    let sample = |n: usize| {
        let k = TAU / n as f64;
        let mid = n / 2 + 5;
        let center = mid as f64;
        let mut s = ElasticSheet::<1>::uniform(2 * mid + 1, 2 * mid + 1, FREE, 0.125).unwrap();
        s.pluck_profile(|[x, _]| [slope / k * (k * (x - center) + FRAC_PI_4).cos()])
            .unwrap();
        let mut error = [0.; 2];
        let mut reference = [0.; 2];
        let omega = 2. * k;
        let omega_p = omega * 3_f64.sqrt();
        for step in 1..=n {
            s.advance().unwrap();
            // Compare the same eight instants on all three meshes.
            if step % (n / 8) != 0 {
                continue;
            }
            let t = s.time_step() * step as f64;
            let pos = s.node_position(mid, mid).unwrap();
            let u = s.at(pos).unwrap().light[0];
            let free = (omega_p * t).cos();
            let expected = -0.25
                * k
                * slope
                * slope
                * ((1. - free) / omega_p.powi(2)
                    + ((omega * t).cos() - free) / (omega_p.powi(2) - omega.powi(2)));
            let optical = slope / k * FRAC_PI_4.cos() * (k * t).cos();
            let observed = [pos[0] - center, u];
            for (i, exact) in [expected, optical].into_iter().enumerate() {
                error[i] += (observed[i] - exact).powi(2);
                reference[i] += exact.powi(2);
            }
        }
        std::array::from_fn::<_, 2, _>(|i| (error[i] / reference[i]).sqrt())
    };
    let [a, b, c] = [8, 16, 32].map(sample);
    println!("relative errors in material and light {a:?} {b:?} {c:?}");
    for i in 0..2 {
        assert!(a[i] > 3. * b[i] && b[i] > 3. * c[i] && c[i] < 0.01);
    }
}

// A small transverse Gaussian splits into two counterpropagating pulses.
// At the moving interface the right-going half reflects with negative
// displacement into the light material and transmits into the dense one.
#[test]
fn a_translating_density_step_reflects_and_transmits_a_weak_pulse() {
    let dense = Material::new(2.25, 1.).unwrap();
    let mut s =
        ElasticSheet::<1>::from_fn(63, 33, 1., 0.125, |x, _| if x < 40 { FREE } else { dense })
            .unwrap();
    let amplitude = 0.001;
    let drift = 0.125;
    s.boost(Wind::new(drift, 0.).unwrap()).unwrap();
    s.pluck_profile(|[x, _]| [amplitude * (-0.5 * ((x - 22.) / 4.).powi(2)).exp()])
        .unwrap();
    let mut reflected = 0_f64;
    let mut transmitted = 0_f64;
    for i in 1..=264 {
        s.advance().unwrap();
        let t = i as f64 * s.time_step();
        if t >= 27. {
            let sample = |x| s.at([x + drift * t, 16.]).unwrap().light[0] / (0.5 * amplitude);
            reflected = reflected.min(sample(28.));
            transmitted = transmitted.max(sample(48.));
        }
    }
    let z = dense.impedance() / FREE.impedance();
    let r = (1. - z) / (1. + z);
    println!("moving interface displacement ratios {reflected:.8} {transmitted:.8}");
    close(reflected, r, 0.01);
    close(transmitted, 1. + r, 0.01);
    close(s.at([46., 16.]).unwrap().material.density(), 2.25, 1e-6);
    close(s.at([42., 16.]).unwrap().material.density(), 1., 1e-6);
}
