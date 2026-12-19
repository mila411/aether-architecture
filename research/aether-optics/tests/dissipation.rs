use aether_optics::{Dissipation, ElasticSheet, Material, Wind};

fn losses() -> Dissipation {
    Dissipation {
        shear_viscosity: 0.32,
        bulk_viscosity: 0.21,
        optical_viscosity: 0.07,
        optical_relaxation_time: 0.,
        absorption_rate: 0.24,
        specific_heat: 1.75,
        conductivity: 0.18,
    }
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a:e} vs {b:e}, tolerance {tol:e}");
}

fn sheet(dt: f64) -> ElasticSheet<2> {
    ElasticSheet::uniform(9, 7, Material::REFERENCE, dt).unwrap()
}

#[test]
fn zero_transport_is_the_original_verlet_solver() {
    let mut s = sheet(0.08);
    s.pluck([4., 3.], [0.1, -0.2]).unwrap();
    s.impulse([2.3, 1.1], [-0.11, 0.04], [0.12, 0.]).unwrap();
    let mut other = s.clone().with_dissipation(Dissipation::default()).unwrap();
    assert!(s.thermal_node(1, 1).is_none());
    assert!(other.thermal_node(9, 0).is_none());
    for _ in 0..64 {
        s.advance().unwrap();
        other.advance().unwrap();
        assert_eq!(s.balance(), other.balance());
        assert_eq!(s.at([4.1, 3.2]), other.at([4.1, 3.2]));
    }
}

#[test]
fn uniform_transverse_motion_decays_exactly_and_heats_each_mass() {
    let p = losses();
    let mut s = sheet(0.1).with_dissipation(p).unwrap();
    let speed = 0.25;
    for y in 0..7 {
        for x in 0..9 {
            let mass = s.thermal_node(x, y).unwrap().capacity / p.specific_heat;
            s.impulse([x as f64, y as f64], [0., 0.], [speed * mass, 0.])
                .unwrap();
        }
    }
    s.boost(Wind::new(0.12, -0.1).unwrap()).unwrap();
    let before = s.balance();
    for _ in 0..40 {
        s.advance().unwrap();
    }
    let rate = speed * (-p.absorption_rate * 4.).exp();
    let rise = 0.5 * (speed * speed - rate * rate) / p.specific_heat;
    let state = s.at([3.2, 2.3]).unwrap();
    close(state.light_rate[0], rate, 1e-14);
    close(state.temperature_rise, rise, 1e-14);
    for y in 0..7 {
        for x in 0..9 {
            close(
                s.thermal_node(x, y).unwrap().temperature_rise(),
                rise,
                1e-14,
            );
        }
    }
    let b = s.balance();
    close(b.thermal, rise * p.specific_heat * before.mass, 1e-13);
    close(b.generated.absorption, b.thermal, 1e-13);
    close(b.energy(), before.energy(), 1e-13);
    assert!(b.generated.optical_viscosity < 1e-25 && b.generated.mechanical() < 1e-25);
    close(b.kinetic, before.kinetic, 1e-14);
}

#[test]
fn heterogeneous_heating_is_local_conservative_and_converges() {
    let run = |steps| {
        let mut s = ElasticSheet::<2>::from_fn(9, 7, 1., 6. / steps as f64, |x, _| {
            if x < 4 {
                Material::REFERENCE
            } else {
                Material::new(1.75, 1.1).unwrap()
            }
        })
        .unwrap()
        .with_dissipation_fn(|x, y| {
            if x + y < 7 {
                losses()
            } else {
                Dissipation {
                    optical_relaxation_time: 0.35,
                    absorption_rate: 0.5,
                    specific_heat: 3.,
                    ..losses()
                }
            }
        })
        .unwrap();
        s.pluck([4.1, 2.9], [0.24, -0.18]).unwrap();
        s.impulse([3.7, 3.2], [0.15, -0.07], [0.04, 0.13]).unwrap();
        let initial = s.balance();
        let mut worst = 0_f64;
        let mut previous = 0.;
        for _ in 0..steps {
            s.advance().unwrap();
            let b = s.balance();
            worst = worst.max((b.energy() / initial.energy() - 1.).abs());
            close(b.thermal, b.generated.total(), 2e-14);
            close(b.angular_momentum, initial.angular_momentum, 3e-13);
            for (p, p0) in b.momentum.into_iter().zip(initial.momentum) {
                close(p, p0, 3e-14);
            }
            assert!(b.thermal >= previous);
            previous = b.thermal;
        }
        let b = s.balance();
        assert!(b.generated.bulk > 0. && b.generated.shear > 0.);
        assert!(b.generated.optical_viscosity > 0. && b.generated.absorption > 0.);
        assert!(b.generated.relaxation > 0.);
        assert!(b.thermal > initial.energy() * 0.65);
        let extracted = s.absorb_light().unwrap();
        assert_eq!(s.balance().thermal, b.thermal);
        close(s.balance().energy() + extracted, b.energy(), 2e-14);
        println!(
            "steps={steps} peak_error={worst:.9} Q={:.9} E0={:.9}",
            b.thermal,
            initial.energy()
        );
        worst
    };
    let [a, b, c] = [75, 150, 300].map(run);
    assert!((3.7..4.3).contains(&(a / b)) && (3.7..4.3).contains(&(b / c)));
}

#[test]
fn conduction_redistributes_heat_without_changing_the_wave() {
    let run = |conductivity| {
        let mut s = sheet(0.05)
            .with_dissipation(Dissipation {
                conductivity,
                ..losses()
            })
            .unwrap();
        s.impulse([4., 3.], [0., 0.], [0.45, 0.]).unwrap();
        for _ in 0..12 {
            s.advance().unwrap();
        }
        s
    };
    let local = run(0.);
    let spread = run(1.);
    assert_eq!(local.balance().generated, spread.balance().generated);
    assert_eq!(
        local.balance().field_energy(),
        spread.balance().field_energy()
    );
    close(local.balance().thermal, spread.balance().thermal, 1e-14);
    let temp = |s: &ElasticSheet<2>, x| s.thermal_node(x, 3).unwrap().temperature_rise();
    assert!(temp(&spread, 4) < temp(&local, 4));
    assert!(temp(&spread, 1) > temp(&local, 1));
}

#[test]
fn invalid_coefficients_and_failed_ticks_never_commit_partial_heat() {
    for p in [
        Dissipation {
            shear_viscosity: -1.,
            ..losses()
        },
        Dissipation {
            bulk_viscosity: f64::NAN,
            ..losses()
        },
        Dissipation {
            optical_viscosity: -0.1,
            ..losses()
        },
        Dissipation {
            optical_relaxation_time: -1.,
            ..losses()
        },
        Dissipation {
            optical_relaxation_time: 1e-6, // unresolved high frequency spring
            ..losses()
        },
        Dissipation {
            absorption_rate: f64::INFINITY,
            ..losses()
        },
        Dissipation {
            specific_heat: 0.,
            ..losses()
        },
        Dissipation {
            conductivity: -1.,
            ..losses()
        },
    ] {
        assert!(sheet(0.1).with_dissipation(p).is_err());
    }
    let mut s = sheet(0.1)
        .with_dissipation(Dissipation {
            optical_relaxation_time: 0.5,
            ..losses()
        })
        .unwrap();
    assert!(s.clone().with_dissipation(losses()).is_err());
    s.pluck([4., 3.], [0.3, 0.]).unwrap();
    s.advance().unwrap();
    assert!(s.balance().thermal > 0.);
    let mut restored = s.clone();
    let position = s.node_position(4, 3).unwrap();
    s.impulse(position, [40., 0.], [0., 0.]).unwrap();
    let (before, node) = (s.balance(), s.thermal_node(4, 3));
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 1);
    assert_eq!(s.balance(), before);
    assert_eq!(s.thermal_node(4, 3), node);
    s.impulse(position, [-40., 0.], [0., 0.]).unwrap();
    s.advance().unwrap();
    restored.advance().unwrap();
    close(s.balance().thermal, restored.balance().thermal, 1e-13);
}

fn exact_relaxation(t: f64) -> [f64; 4] {
    // q'' = −3 q − 8(q − z), z' = 3(q − z), q(0) = 1, q'(0) = z(0) = 0.
    // Characteristic polynomial (s+1)((s+1)²+8), so one real root and
    // one oscillating pair. No fitted decay curve or reference integrator.
    let w = 8_f64.sqrt();
    let (sin, cos) = (w * t).sin_cos();
    let q = (-t).exp() * (-0.25 + 1.25 * cos + sin / w);
    let v = (-t).exp() * (0.25 - 0.25 * cos - 11. * sin / w);
    let e = (-t).exp() * (0.125 + 0.875 * cos - 2. * sin / w);
    let elastic = 8. * e * e / 11.;
    let total = elastic + (v * v + 3. * q * q) / 11.;
    [q, v, elastic, total]
}

#[test]
fn finite_stress_relaxation_matches_the_exact_standard_linear_solid() {
    // Free square, transverse mode (0, 1, −1, 0), λ = 3.
    let run = |steps| {
        let dt = 4. / steps as f64;
        let mut s = ElasticSheet::<1>::uniform(2, 2, Material::REFERENCE, dt)
            .unwrap()
            .with_dissipation(Dissipation {
                optical_viscosity: 8. / 9.,
                optical_relaxation_time: 1. / 3.,
                ..Default::default()
            })
            .unwrap();
        let eps = 1e-5;
        s.pluck_profile(|[x, y]| [eps * (x - y)]).unwrap();
        let initial = s.balance().energy();
        let mut worst = 0_f64;
        for k in 0..=steps {
            if k > 0 {
                s.advance().unwrap();
            }
            let [q, v, elastic, total] = exact_relaxation(k as f64 * dt);
            let p = s.at(s.node_position(1, 0).unwrap()).unwrap();
            let b = s.balance();
            assert_eq!(b.generated.optical_viscosity, 0.);
            close(b.thermal / initial, b.generated.relaxation / initial, 1e-13);
            for error in [
                p.light[0] / eps - q,
                p.light_rate[0] / eps - v,
                b.relaxation / initial - elastic,
                b.optical / initial - total,
                b.thermal / initial - (1. - total),
            ] {
                worst = worst.max(error.abs());
            }
        }
        worst
    };
    let [a, b, c] = [250, 500, 1000].map(run);
    println!("standard linear solid: {a:e} {b:e} {c:e}");
    assert!((3.8..4.2).contains(&(a / b)) && (3.8..4.2).contains(&(b / c)));
    assert!(c < 1e-4);
}

#[test]
fn relaxing_material_starts_unstressed_and_can_be_fully_extracted() {
    let mut s = sheet(0.05);
    s.pluck([4., 3.], [0.1, 0.2]).unwrap();
    let initial = s.balance();
    let mut s = s
        .with_dissipation(Dissipation {
            optical_relaxation_time: 0.5,
            ..losses()
        })
        .unwrap();
    assert_eq!(s.balance(), initial);
    s.pluck([3., 4.], [-0.2, 0.05]).unwrap();
    for _ in 0..15 {
        s.advance().unwrap();
    }
    let b = s.balance();
    assert!(b.relaxation > 0. && b.generated.relaxation > 0.);
    assert_eq!(s.absorb_light().unwrap(), b.optical);
    close(s.balance().energy() + b.optical, b.energy(), 1e-14);
    for _ in 0..20 {
        s.advance().unwrap();
        assert_eq!(s.balance().generated.optical(), b.generated.optical());
        assert_eq!(s.balance().optical, 0.);
        assert_eq!(s.balance().relaxation, 0.);
    }
}

#[test]
fn smooth_standing_wave_converges_in_space_including_the_heat_fraction() {
    // On a free square the continuum field cos(π x / n) has eigenvalue
    // 3r² with r = π/(√3 n). Use t' = r t, scale the relaxation time
    // and amplitude with the cell count, and keep H = 8/3 fixed.
    let sample = |n: usize| {
        let k = std::f64::consts::PI / n as f64;
        let r = k / 3_f64.sqrt();
        let mut s = ElasticSheet::<1>::uniform(n + 1, n + 1, Material::REFERENCE, 0.125)
            .unwrap()
            .with_dissipation(Dissipation {
                optical_viscosity: 8. / (9. * r),
                optical_relaxation_time: 1. / (3. * r),
                ..Default::default()
            })
            .unwrap();
        let eps = 1e-5 * n as f64;
        s.pluck_profile(|[x, _]| [eps * (k * x).cos()]).unwrap();
        let initial = s.balance().energy();
        let mut errors = [0_f64; 4];
        for step in 1..=8 * n {
            s.advance().unwrap();
            if step % n != 0 {
                continue;
            }
            let [q, v, elastic, total] = exact_relaxation(step as f64 * s.time_step() * r);
            let p = s.at(s.node_position(0, n / 2).unwrap()).unwrap();
            let b = s.balance();
            let differences = [
                p.light[0] / eps - q,
                p.light_rate[0] / (eps * r) - v,
                b.relaxation / initial - elastic,
                b.thermal / initial - (1. - total),
            ];
            for (peak, difference) in errors.iter_mut().zip(differences) {
                *peak = peak.max(difference.abs());
            }
        }
        errors
    };
    let [a, b, c] = [4, 8, 16].map(sample);
    println!("grid errors [u, v, stored, heat] {a:?} {b:?} {c:?}");
    for i in 0..4 {
        assert!(a[i] > 3.5 * b[i] && b[i] > 3.5 * c[i] && c[i] < 0.01);
    }
}
