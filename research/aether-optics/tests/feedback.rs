use aether_optics::{Dissipation, ElasticSheet, Material, ThermalFeedback, Wind};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a:e} vs {b:e} (tol {tol:e})");
}

fn law() -> ThermalFeedback {
    ThermalFeedback {
        expansion: 0.075,
        modulus_slope: 0.8,
        viscosity_slope: 1.4,
    }
}

fn loss() -> Dissipation {
    Dissipation {
        shear_viscosity: 0.32,
        bulk_viscosity: 0.25,
        optical_viscosity: 0.09,
        optical_relaxation_time: 0.3,
        absorption_rate: 0.27,
        specific_heat: 1.2,
        conductivity: 0.18,
    }
}

// A uniform transverse velocity deposits heat by local absorption
// with no transient optical gradients or external heat source.
fn uniform_heat(law: ThermalFeedback, speed: f64) -> ElasticSheet<1> {
    let p = Dissipation {
        absorption_rate: 1.,
        conductivity: 0.25,
        optical_relaxation_time: 0.5,
        ..Dissipation::viscous(0.6)
    };
    let mut s = ElasticSheet::<1>::uniform(4, 4, Material::REFERENCE, 0.03)
        .unwrap()
        .with_dissipation(p)
        .unwrap()
        .with_thermal_feedback(law)
        .unwrap();
    for y in 0..4 {
        for x in 0..4 {
            let m = s.thermal_node(x, y).unwrap().capacity;
            s.impulse([x as f64, y as f64], [0., 0.], [speed * m])
                .unwrap();
        }
    }
    s
}

#[test]
fn a_uniform_bath_changes_stiffness_and_viscosity_without_inventing_mass() {
    for sign in [-1., 1.] {
        let law = ThermalFeedback {
            expansion: 0.,
            modulus_slope: sign * 0.5,
            viscosity_slope: sign * 1.3,
        };
        let mut s = uniform_heat(law, 0.7);
        let b = s.balance();
        for _ in 0..100 {
            s.advance().unwrap();
        }
        let rise = 0.5 * 0.7_f64.powi(2) * (1. - (-6_f64).exp());
        let local = s.at([1.5, 1.5]).unwrap();
        let p = local.dissipation;
        close(local.temperature_rise, rise, 1e-13);
        close(local.material.density(), 1., 1e-13);
        close(
            local.material.shear_modulus(),
            1. + law.modulus_slope * rise,
            1e-13,
        );
        let ratio = (law.viscosity_slope * rise).exp();
        close(p.shear_viscosity, 0.6 * ratio, 1e-13);
        close(p.bulk_viscosity, 0.6 * ratio, 1e-13);
        close(p.optical_viscosity, 0.6 * ratio, 1e-13);
        close(p.optical_relaxation_time, 0.5 * ratio, 1e-13);
        close(p.relaxation_modulus(), 1.2, 1e-13);
        close(s.balance().entropy_change(), 9. * rise.ln_1p(), 1e-12);
        close(s.balance().energy(), b.energy(), 1e-12);
        assert_eq!(b.mass, s.balance().mass);
    }
}

#[test]
fn free_expansion_reaches_the_zero_stress_density_and_cools_adiabatically() {
    let mut s = uniform_heat(law(), 0.7);
    let initial = s.balance();
    for _ in 0..1600 {
        s.advance().unwrap();
    }
    let local = s.at([1.62, 1.5]).unwrap();
    let b = s.balance();
    let theta = local.element_temperature_rise;
    let j = local.area_ratio;
    let beta = 4. * law().expansion;
    println!(
        "J={j:.10} ΔT={theta:.10} ρ={} energy error={:e}",
        local.material.density(),
        b.energy() / initial.energy() - 1.
    );
    assert!(j > 1.01 && local.material.density() < 0.99);
    close(j * local.material.density(), 1., 1e-14);
    close(
        local.material.shear_modulus() * (j - 1. + j.ln()),
        beta * theta,
        1e-6,
    );
    assert!(theta < 0.7_f64.powi(2) / 2.);
    assert!(b.thermal < b.generated.total() && b.thermoelastic > 0.);
    assert_eq!(initial.mass, b.mass);
    close(b.energy(), initial.energy(), 1e-5);
}

#[test]
fn reversible_plucks_and_extraction_conserve_entropy_and_pay_the_actual_work() {
    let mut s = ElasticSheet::<1>::uniform(7, 5, Material::REFERENCE, 0.05)
        .unwrap()
        .with_dissipation(Dissipation::default())
        .unwrap()
        .with_thermal_feedback(law())
        .unwrap();
    s.pluck([3., 2.], [0.4]).unwrap();
    let b = s.balance();
    assert!(b.thermal > 0. && b.thermoelastic < 0. && b.generated.total() == 0.);
    close(b.entropy_change(), 0., 1e-13);
    let removed = s.absorb_light().unwrap();
    assert!(removed > b.optical);
    close(removed, b.energy(), 1e-13);
    close(s.balance().energy(), 0., 1e-13);
    s.pluck([3., 2.], [0.2]).unwrap();
    for _ in 0..50 {
        s.advance().unwrap();
        close(s.balance().entropy_change(), 0., 1e-13);
    }
    let before = s.balance();
    let extracted = s.absorb_light().unwrap();
    close(before.energy(), extracted + s.balance().energy(), 1e-12);
    close(s.balance().entropy_change(), 0., 1e-13);
    assert_eq!(s.balance().optical, 0.);
}

#[test]
fn two_way_coupling_converges_and_entropy_never_decreases() {
    let run = |steps| {
        let mut s = ElasticSheet::<2>::from_fn(7, 5, 1.2, 4. / steps as f64, |x, _| {
            Material::new(1. + x as f64 * 0.05, 0.9).unwrap()
        })
        .unwrap()
        .with_dissipation_fn(|x, _| {
            if x < 3 {
                loss()
            } else {
                Dissipation {
                    optical_relaxation_time: 0.,
                    specific_heat: 1.8,
                    ..loss()
                }
            }
        })
        .unwrap()
        .with_thermal_feedback(law())
        .unwrap();
        s.pluck([3., 2.], [0.35, -0.1]).unwrap();
        s.impulse([2.1, 1.8], [0.15, 0.07], [0., 0.08]).unwrap();
        s.boost(Wind::new(0.05, -0.03).unwrap()).unwrap();
        let initial = s.balance();
        let mut prev = initial;
        let mut peak = 0_f64;
        for _ in 0..steps {
            s.advance().unwrap();
            let b = s.balance();
            let err = (b.energy() / initial.energy() - 1.).abs();
            peak = peak.max(err);
            assert!(b.entropy_change() >= prev.entropy_change() - 1e-13);
            assert!(b.generated.total() >= prev.generated.total());
            close(b.energy() - b.entropy_change(), b.availability(), 1e-13);
            assert_eq!(b.mass, initial.mass);
            close(b.momentum[0], initial.momentum[0], 1e-13);
            close(b.momentum[1], initial.momentum[1], 1e-13);
            close(b.angular_momentum, initial.angular_momentum, 1e-12);
            prev = b;
        }
        assert!(prev.generated.relaxation > 0. && prev.generated.optical_viscosity > 0.);
        assert!(prev.availability() < initial.availability());
        (peak, s.at([3.1, 2.1]).unwrap().temperature_rise)
    };
    let [a, b, c] = [50, 100, 200].map(run);
    println!("peak error and temperature {a:?} {b:?} {c:?}");
    for ratio in [a.0 / b.0, b.0 / c.0, (a.1 - b.1) / (b.1 - c.1)] {
        assert!((3.5..4.5).contains(&ratio), "{ratio}");
    }
}

#[test]
fn invalid_materials_and_overheated_steps_fail_atomically() {
    let base = || ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.08).unwrap();
    assert!(base().with_thermal_feedback(law()).is_err());
    for p in [
        ThermalFeedback {
            expansion: f64::INFINITY,
            ..law()
        },
        ThermalFeedback {
            modulus_slope: f64::NAN,
            ..law()
        },
        ThermalFeedback {
            viscosity_slope: f64::NEG_INFINITY,
            ..law()
        },
        ThermalFeedback {
            expansion: 1000.,
            ..law()
        },
    ] {
        assert!(base()
            .with_dissipation(loss())
            .unwrap()
            .with_thermal_feedback(p)
            .is_err());
    }
    let mut s = base()
        .with_dissipation(loss())
        .unwrap()
        .with_thermal_feedback(law())
        .unwrap();
    assert!(s.clone().with_thermal_feedback(law()).is_err());
    let dark = s.balance();
    assert!(s.pluck([2., 2.], [10.]).is_err());
    assert_eq!(s.balance(), dark);
    s.pluck([2., 2.], [0.2]).unwrap();
    s.advance().unwrap();
    let mut control = s.clone();
    let pos = s.node_position(2, 2).unwrap();
    s.impulse(pos, [0., 0.], [100.]).unwrap();
    let before = s.balance();
    let state = s.at(pos).unwrap();
    assert!(s.advance().is_err());
    assert_eq!(s.tick(), 1);
    assert_eq!(s.balance(), before);
    assert_eq!(s.at(pos).unwrap(), state);
    s.impulse(pos, [0., 0.], [-100.]).unwrap();
    s.advance().unwrap();
    control.advance().unwrap();
    close(s.balance().energy(), control.balance().energy(), 1e-12);
    close(s.balance().thermal, control.balance().thermal, 1e-12);
}

#[test]
fn transverse_kick_is_atomic_and_receiver_power_integrates_to_absorbed_work() {
    let mut s = ElasticSheet::<2>::uniform(3, 3, Material::REFERENCE, 0.02)
        .unwrap()
        .with_dissipation(Dissipation {
            absorption_rate: 0.8,
            ..Default::default()
        })
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.,
            ..law()
        })
        .unwrap();
    let initial = s.balance();
    assert!(s
        .kick_profile(|[x, y]| [if x + y == 4 { f64::NAN } else { 0.7 }, 0.])
        .is_err());
    assert_eq!(s.balance(), initial);
    assert!(s.kick_profile(|_| [0.; 2]).is_err());
    assert!(s.absorption_power(3, 0).is_none());
    let mut heat = 0.;
    let mut prev = 0.;
    for pass in 0..2 {
        let before = s.balance().energy();
        s.kick_profile(|_| if pass == 0 { [0.2, 0.] } else { [0., 0.2] })
            .unwrap();
        close(s.balance().energy() - before, 0.08, 1e-13);
        for step in 0..=100 {
            if step > 0 {
                s.advance().unwrap();
            }
            let mut power = 0.;
            for y in 0..3 {
                for x in 0..3 {
                    let p = s.absorption_power(x, y).unwrap();
                    power += p[0] + p[1];
                    if pass == 0 {
                        assert_eq!(p[1], 0.);
                    }
                }
            }
            if step > 0 {
                heat += 0.5 * s.time_step() * (prev + power);
            }
            prev = power;
        }
        close(heat, s.balance().generated.absorption, 1.5e-5);
    }
}

#[test]
fn thermally_available_work_obeys_the_energy_bound_even_after_extraction() {
    let mut s = uniform_heat(law(), 0.45);
    for _ in 0..100 {
        s.advance().unwrap();
    }
    s.absorb_light().unwrap();
    let b = s.balance();
    assert_eq!(b.optical, 0.);
    assert!(b.thermal_availability > 0.);
    let min_mass = s.thermal_node(0, 0).unwrap().capacity;
    close(
        0.5 * min_mass * s.signal_speed_bound().powi(2),
        b.availability(),
        1e-12,
    );
    let bound = s.signal_speed_bound();
    s.boost(Wind::new(0.05, -0.1).unwrap()).unwrap();
    close(s.signal_speed_bound(), bound, 1e-12);
}

#[test]
fn viscosity_alone_does_not_make_stored_heat_recoverable() {
    let mut s = uniform_heat(
        ThermalFeedback {
            viscosity_slope: -0.5,
            ..Default::default()
        },
        0.4,
    );
    for _ in 0..30 {
        s.advance().unwrap();
    }
    s.absorb_light().unwrap();
    let b = s.balance();
    assert!(b.thermal_availability > 0.);
    close(b.generated.total(), b.thermal, 1e-13);
    close(s.signal_speed_bound(), 0., 1e-13);
}

// This free square has a transverse eigenvector (0, 1, −1, 0) with
// eigenvalue 3. Once the uniform heater is extracted, the infinitesimal
// probe must follow the damped oscillator at the *heated* coefficients.
#[test]
fn a_weak_second_wave_has_the_predicted_hot_frequency_and_decay_rate() {
    const DT: f64 = 0.002;
    const AMP: f64 = 1e-5;
    let p = Dissipation {
        absorption_rate: 1.,
        specific_heat: 0.5,
        optical_viscosity: 0.12,
        ..Default::default()
    };
    for sign in [1., -1.] {
        let law = ThermalFeedback {
            expansion: 0.,
            modulus_slope: sign * 1.5,
            viscosity_slope: sign * 2.,
        };
        let mut s = ElasticSheet::<1>::uniform(2, 2, Material::REFERENCE, DT)
            .unwrap()
            .with_dissipation(p)
            .unwrap()
            .with_thermal_feedback(law)
            .unwrap();
        s.kick_profile(|_| [0.6]).unwrap();
        for _ in 0..500 {
            s.advance().unwrap();
        }
        s.absorb_light().unwrap();
        let theta = 0.36 * (1. - (-2_f64).exp());
        close(s.at([0., 0.]).unwrap().temperature_rise, theta, 1e-12);
        let h = 0.5 * (1. + 3. * 0.12 * (sign * 2. * theta).exp());
        let w = (3. * (1. + sign * 1.5 * theta) - h * h).sqrt();
        s.kick_profile(|[x, y]| [AMP * (x as f64 - y as f64)])
            .unwrap();
        let mut peak = 0_f64;
        for n in 1..=1000 {
            s.advance().unwrap();
            let t = n as f64 * DT;
            let e = (-h * t).exp();
            let u = e * (w * t).sin() / w;
            let v = e * (w * t).cos() - h * u;
            let read = s.at(s.node_position(1, 0).unwrap()).unwrap();
            peak = peak
                .max((read.light[0] / AMP - u).abs())
                .max((read.light_rate[0] / AMP - v).abs());
        }
        println!("ΔT={theta:.7} h={h:.7} ω={w:.7} max_error={peak:e}");
        assert!(peak < 5e-6);
    }
}
