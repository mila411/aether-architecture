use aether_optics::{scatter, Material, Plane, Scattering};
use std::f64::consts::{FRAC_PI_2, TAU};

const A: Material = Material::REFERENCE;

fn medium(rho: f64, g: f64) -> Material {
    Material::new(rho, g).unwrap()
}

fn interface(a: Material, b: Material, degrees: f64, ppw: usize) -> Scattering {
    let mut cells = vec![a; 2 * ppw];
    cells[ppw..].fill(b);
    scatter(&cells, ppw, degrees.to_radians()).unwrap()
}

fn close(value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{value} vs {expected} ± {tolerance}"
    );
}

#[test]
fn material_parameters_and_probe_locations_are_checked() {
    for bad in [0., -1., f64::INFINITY, f64::NAN] {
        assert!(Material::new(bad, 1.).is_err());
        assert!(Material::new(1., bad).is_err());
    }
    assert!(Material::new(f64::MAX, 2.).is_err());
    assert!(Material::new(1e-300, 1e-300).is_err());
    let b = medium(2.25, 1.);
    close(b.speed(), 2. / 3., 1e-15);
    close(b.impedance(), 1.5, 1e-15);
    assert!(scatter(&[], 80, 0.).is_err());
    assert!(scatter(&[A, b, A, A], 80, 0.).is_err());
    assert!(scatter(&[A, A, A, b], 80, 0.).is_err());
    for scale in [0, 7, 11] {
        assert!(scatter(&[A, A, b, b], scale, 0.).is_err());
    }
    for angle in [-FRAC_PI_2, FRAC_PI_2, f64::NAN] {
        assert!(scatter(&[A; 4], 120, angle).is_err());
    }
    assert!(Plane::with_materials(3, 4, &[A; 11]).is_err());
}

#[test]
fn identical_media_and_the_two_independent_material_controls() {
    for angle in [0., 30., 50., 89.] {
        let through = interface(A, A, angle, 120);
        close(through.reflectance, 0., 1e-20);
        close(through.transmittance, 1., 1e-10);
        assert!(through.reflected_angle.is_none());

        // Same speed, different impedance. There is reflection without bending.
        let equal_speed = interface(A, medium(2., 2.), angle, 120);
        close(equal_speed.reflectance, 1. / 9., 1e-10);
        close(
            equal_speed.reflected_angle.unwrap(),
            equal_speed.transmitted_angle.unwrap(),
            1e-10,
        );
    }
    // Same impedance, different speed. Normal incidence passes in the continuum limit.
    let matched = medium(1.5, 2. / 3.);
    close(interface(A, matched, 0., 120).reflectance, 0., 1e-7);
    assert!(interface(A, matched, 40., 120).reflectance > 0.001);
}

#[test]
fn changing_density_or_softening_can_reverse_the_reflected_displacement() {
    let mut angles = Vec::new();
    for (b, sign) in [(medium(2.25, 1.), -1.), (medium(1., 4. / 9.), 1.)] {
        let s = interface(A, b, 0., 120);
        let reflected = s.reflection_at(119.5);
        close(reflected.re, sign * 0.2, 0.0003);
        close(reflected.im, 0., 1e-11);
        close(s.reflectance, 0.04, 1e-4);
        close(s.transmittance, 0.96, 1e-4);
        angles.push(interface(A, b, 30., 120).transmitted_angle.unwrap());
    }
    close(angles[0], angles[1], 1e-12);
}

#[test]
fn measured_flux_and_angle_converge_to_the_continuum_laws() {
    let b = medium(2.25, 1.);
    let incident = 30_f64.to_radians();
    let refracted = (incident.sin() / 1.5).asin();
    let p = incident.cos();
    let q = 1.5 * refracted.cos();
    let r = ((p - q) / (p + q)).powi(2);
    let t = 4. * p * q / (p + q).powi(2);
    let mut last = [f64::INFINITY; 2];
    for ppw in [30, 60, 120, 240] {
        let s = interface(A, b, 30., ppw);
        let angle = s.transmitted_angle.unwrap();
        println!(
            "ppw {ppw} · R {:.10} · T {:.10} · θr {:.8}° · θt {:.8}°",
            s.reflectance,
            s.transmittance,
            s.reflected_angle.unwrap().to_degrees(),
            angle.to_degrees()
        );
        let errors = [(s.reflectance - r).abs(), (refracted - angle).abs()];
        for (e, prior) in errors.iter().zip(last) {
            assert!(*e < prior / 3.9);
        }
        last = errors;
        close(s.reflectance + s.transmittance, 1., 2e-12);
        if ppw == 120 {
            close(s.reflectance, r, 1e-4);
            close(s.transmittance, t, 1e-4);
            close(s.reflected_angle.unwrap(), incident, 1e-4);
            close(angle, refracted, 1e-4);
            let back = interface(b, A, -refracted.to_degrees(), ppw);
            close(back.transmittance, s.transmittance, 1e-11);
            close(back.transmitted_angle.unwrap(), -incident, 1e-4);
        }
    }
}

#[test]
fn total_internal_reflection_leaves_an_evanescent_field_not_a_transmitted_ray() {
    let dense = medium(2.25, 1.);
    let critical = (1. / dense.index()).asin().to_degrees();
    let below = interface(dense, A, critical - 0.01, 120);
    let at = interface(dense, A, critical, 120);
    let above = interface(dense, A, 50., 120);
    assert!(below.transmittance > 0.01 && below.transmitted_angle.is_some());
    close(at.reflectance, 1., 1e-10);
    assert!(at.transmitted_angle.is_none() && at.decay_length.is_none());
    close(above.reflectance, 1., 1e-11);
    close(above.transmittance, 0., 1e-11);
    assert!(above.transmitted_angle.is_none());
    assert!(above.field[120].amplitude() > 1.);
    assert!(above.field[160].amplitude() < above.field[120].amplitude());
    let expected = 1. / (TAU * ((1.5 * 50_f64.to_radians().sin()).powi(2) - 1.).sqrt());
    close(above.decay_length.unwrap(), expected, 2e-5);
}

#[test]
fn two_boundaries_can_restore_transmission() {
    let dense = medium(2.25, 1.);
    let gap = |width: usize| {
        let mut cells = vec![dense; 4 + width];
        cells[2..width + 2].fill(A);
        let s = scatter(&cells, 120, 50_f64.to_radians()).unwrap();
        close(s.reflectance + s.transmittance, 1., 2e-12);
        s.transmittance
    };
    assert!(gap(15) > gap(30) && gap(30) > 0.3 && gap(120) < 0.005);

    // A quarter-wave matching film: n = 1.25 between 1 and 1.5625.
    let mut film = vec![medium(1.25_f64.powi(2), 1.); 28];
    film[..2].fill(A);
    film[26..].fill(medium(1.25_f64.powi(4), 1.));
    let coated = scatter(&film, 120, 0.).unwrap();
    assert!(coated.reflectance < 1e-6);
    assert!(interface(A, film[26], 0., 120).reflectance > 0.04);
}

#[test]
fn flux_is_conserved_locally_even_in_a_graded_stack() {
    let mut cells = vec![A; 2];
    for i in 0..100 {
        let v = (i as f64 / 20.).sin().powi(2);
        cells.push(medium(1. + v, 1. - v / 2.));
    }
    cells.extend([medium(2., 2.); 2]);
    let s = scatter(&cells, 96, 0.6).unwrap();
    for (mat, u) in cells.windows(2).zip(s.field.windows(2)) {
        let g = 2. / (1. / mat[0].shear_modulus() + 1. / mat[1].shear_modulus());
        let flux = std::f64::consts::PI * 96. * g * (u[0].re * u[1].im - u[0].im * u[1].re);
        close(flux / s.incident_flux, s.transmittance, 2e-12);
    }
    close(s.transmittance + s.reflectance, 1., 2e-12);
}

#[test]
fn reference_grid_matches_the_uniform_solver_and_large_contrasts_stay_stable() {
    let mut original = Plane::new(11, 9).unwrap();
    let mut mapped = Plane::with_materials(11, 9, &[A; 99]).unwrap();
    close(original.time_step(), mapped.time_step(), 1e-15);
    // A thin soft strip with very little inertia has large face accelerations
    // even though the speed in every cell is the same.
    let mut cells = [A; 99];
    for y in 1..8 {
        for x in 1..10 {
            if (x + y) % 2 == 0 {
                cells[y * 11 + x] = medium(1e-6, 1e-6);
            }
        }
    }
    let mut contrast = Plane::with_materials(11, 9, &cells).unwrap();
    assert!(contrast.time_step() < 0.5);
    for step in 0..500 {
        let mut edge = [0.; 9];
        if step == 0 {
            edge[4] = 1.;
        }
        for p in [&mut original, &mut mapped, &mut contrast] {
            p.step(&edge).unwrap();
        }
        for y in 0..9 {
            for (a, b) in original.row(y).unwrap().iter().zip(mapped.row(y).unwrap()) {
                close(*a, *b, 1e-12);
            }
            assert!(contrast.row(y).unwrap().iter().all(|u| u.abs() < 5.));
        }
    }
}

// Independent transient experiment. Use neither tangential modes nor any
// radiation condition. The centre row cannot yet see the top or bottom edge.
#[test]
fn a_finite_pulse_splits_in_the_time_domain_after_reaching_the_material_change() {
    const W: usize = 126;
    const H: usize = 421;
    let b = medium(1., 4. / 9.);
    let mut plane = Plane::from_fn(W, H, |x, _| if x < 58 { A } else { b }).unwrap();
    let dt = plane.time_step();
    let mut edge = vec![0.; H];
    let (mut incoming, mut reflected, mut through) = (0., 0., 0.);
    let ticks = (138. / dt).ceil() as usize;
    assert!(ticks < H / 2);
    for step in 1..=ticks {
        let t = step as f64 * dt;
        let drive = if t < 42. {
            (std::f64::consts::PI * t / 42.).sin().powi(4)
        } else {
            0.
        };
        edge[1..H - 1].fill(drive);
        plane.step(&edge).unwrap();
        let next = plane.row(H / 2).unwrap();
        if step <= 58 {
            assert_eq!(next[58], 0.);
        }
        let flow = |x| dt * plane.face_flux((x, H / 2), (x + 1, H / 2)).unwrap();
        if t < 78. {
            incoming += flow(28);
        } else {
            reflected -= flow(28);
        }
        through += flow(68);
    }
    let (r, t) = (reflected / incoming, through / incoming);
    println!("transient · R {r:.8} · T {t:.8} · R+T {:.8}", r + t);
    close(r, 0.04, 0.002);
    close(t, 0.96, 0.002);
    close(r + t, 1., 1e-5);
}

// A plane pulse hits a diagonal material boundary. The grid only sees a
// map of masses and springs. Estimate the transmitted direction from four
// arrival times, without imposing a tangential wavenumber or fitting Snell.
#[test]
fn a_tilted_boundary_turns_the_pulse_on_the_2d_grid() {
    const W: usize = 132;
    const H: usize = 421;
    let b = medium(2.25, 1.);
    let mut plane = Plane::from_fn(W, H, |x, y| if x + y < H / 2 + 60 { A } else { b }).unwrap();
    let mut edge = vec![0.; H];
    let mut traces = [const { Vec::new() }; 4];
    let probes = [(74, H / 2), (84, H / 2), (79, H / 2 - 5), (79, H / 2 + 5)];
    for step in 1..=200 {
        let time = step as f64 * plane.time_step();
        let drive = if time < 36. {
            (std::f64::consts::PI * time / 36.).sin().powi(4)
        } else {
            0.
        };
        edge[1..H - 1].fill(drive);
        plane.step(&edge).unwrap();
        for (trace, (x, y)) in traces.iter_mut().zip(probes) {
            trace.push(plane.row(y).unwrap()[x]);
        }
    }
    let [left, right, up, down] = traces.map(|u| {
        let (i, &v) = u
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        // Peak time with a three-point parabolic interpolation.
        let offset = 0.5 * (u[i - 1] - u[i + 1]) / (u[i - 1] - 2. * v + u[i + 1]);
        (i as f64 + offset) * plane.time_step()
    });
    let dx = (right - left) / 10.;
    let dy = (down - up) / 10.;
    let angle = 45. - dy.atan2(dx).to_degrees();
    let index = dx.hypot(dy);
    println!("2D pulse · refracted {angle:.6}° · inferred index {index:.6}");
    close(
        angle,
        (45_f64.to_radians().sin() / 1.5).asin().to_degrees(),
        0.5,
    );
    close(index, 1.5, 0.035);
}

// Compare the numerical solver to a continuum calculation over every
// incidence in the example. These expressions never enter the field update.
#[test]
fn angular_sweep_matches_independent_single_interface_and_slab_solutions() {
    let dense = medium(2.25, 1.);
    let media = [
        A,
        dense,
        medium(1., 4. / 9.),
        medium(2., 2.),
        medium(1.5, 2. / 3.),
    ];
    let mut balance = 0_f64;
    let mut single = 0_f64;
    let mut angle = 0_f64;
    let mut slab = 0_f64;
    for degree in 0..90 {
        let theta = (degree as f64).to_radians();
        for a in media {
            for b in media {
                let meas = scatter(&[a, a, b, b], 360, theta).unwrap();
                let sin_t = a.index() / b.index() * theta.sin();
                let (r, t) = if sin_t < 1. {
                    let transmitted = sin_t.asin();
                    let p = a.impedance() * theta.cos();
                    let q = b.impedance() * transmitted.cos();
                    let difference = meas.transmitted_angle.unwrap() - transmitted;
                    angle = angle.max(difference.to_degrees().abs());
                    (((p - q) / (p + q)).powi(2), 4. * p * q / (p + q).powi(2))
                } else {
                    assert!(meas.transmitted_angle.is_none());
                    (1., 0.)
                };
                single = single
                    .max((r - meas.reflectance).abs())
                    .max((t - meas.transmittance).abs());
                balance = balance.max((meas.reflectance + meas.transmittance - 1.).abs());
            }
        }
        // Symmetric A/B/A layer, G=1 throughout. Continue sin(k d) to
        // i sinh(κ d) for the evanescent regime. No transfer matrix code
        // or estimated coefficients from the numerical field are reused.
        let p = dense.index() * theta.cos();
        let q2 = 1. - (dense.index() * theta.sin()).powi(2);
        for thickness in [45, 90, 180, 360] {
            let mut cells = vec![dense; 4 + thickness];
            cells[2..2 + thickness].fill(A);
            let meas = scatter(&cells, 360, theta).unwrap();
            let q = q2.abs().sqrt();
            let phase = TAU * q * thickness as f64 / 360.;
            let interference = if q2 > 0. { phase.sin() } else { phase.sinh() };
            let factor = (p * p - q2) / (2. * p * q) * interference;
            let t = 1. / (1. + factor * factor);
            slab = slab.max((t - meas.transmittance).abs());
            balance = balance.max((meas.transmittance + meas.reflectance - 1.).abs());
        }
    }
    println!("2610 cases · max error in R or T {single:.4e} · θt {angle:.4e}° · slab T {slab:.4e} · balance {balance:.4e}");
    assert!(single < 2e-5 && angle < 0.001 && slab < 4e-5 && balance < 1e-10);
}

#[test]
fn sampled_steady_wave_advances_in_space_and_time() {
    let s = interface(A, A, 30., 120);
    close(s.displacement(0, 0., 0.).unwrap(), 1., 1e-12);
    close(s.displacement(0, 0., 0.25).unwrap(), 0., 1e-12);
    close(s.displacement(0, 1., 0.).unwrap(), -1., 1e-12);
    close(s.displacement(0, 1., 0.5).unwrap(), 1., 1e-12);
    assert_eq!(s.displacement(s.field.len(), 0., 0.), None);
    assert_eq!(s.displacement(0, f64::INFINITY, 1.), None);
}
