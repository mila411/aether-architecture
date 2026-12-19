//! Checks from outside the apparatus. Only the count log is used by the fit.
use aether_optics::{
    observer::{Bench, Counts, Observer, Port, Ruler},
    ArmLaw, Material, Michelson, Wind, C,
};
use std::cmp::Ordering::{Equal, Greater, Less};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

type Result<T = ()> = std::result::Result<T, &'static str>;
const M: Material = Material::REFERENCE;
const FIXED: Ruler = Ruler::RIGID;

fn moving(x: f64, y: f64) -> Result<Bench> {
    Bench::new(M, Wind::STILL, [x, y], 0., 1.)
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() < 1e-11 * (1. + a.abs().max(b.abs())),
        "{a} vs {b}"
    );
}
fn angle_distance(a: f64, b: f64) -> f64 {
    ((a - b + FRAC_PI_2).rem_euclid(PI) - FRAC_PI_2).abs()
}

#[test]
fn no_clock_tick_without_a_local_return() -> Result {
    use Port::*;
    let mut eye = Observer::new(3)?;
    for port in [X, Y, Clock, Y, Diagonal, Clock, AntiDiagonal, Y] {
        assert!(eye.receive(port)?.is_none());
    }
    assert_eq!(
        eye.receive(Clock)?,
        Some(Counts {
            ticks: 3,
            returns: [1, 1, 3, 1]
        })
    );
    assert!(eye.receive(Clock).is_err());
    assert!(Observer::new(0).is_err());
    Ok(())
}

#[test]
fn arms_follow_independent_wavefronts_and_the_clock_is_an_arm() -> Result {
    let b = moving(0.6, 0.)?;
    let light = b.light(FIXED)?;
    let [[out, back], _, [up, down], _] = light.legs_seconds();
    near(out * C, 2.5);
    near(back * C, 0.625);
    near(up * C, 1.25);
    near(down * C, 1.25);
    near(light.clock_seconds() * C, 1.25);
    let normal = b.relax(M)?;
    assert!(normal.steps > 0 && normal.final_energy < normal.initial_energy);
    assert!(normal.residual <= 1e-13);
    near(normal.ruler.mark([1., 0.])[0], 0.8);
    near(normal.ruler.mark([0., 1.])[1], 1.);
    let balanced = b.light(normal.ruler)?;
    for pair in balanced.legs_seconds() {
        near(pair.iter().sum::<f64>() * C, 2.5);
    }
    Ok(())
}

#[test]
fn the_same_geometry_follows_from_energy_relaxation_and_the_old_imposed_control() -> Result {
    for speed in [0., 0.1, 0.6, 0.9] {
        let w = Wind::new(-speed, 0.)?;
        for angle in [0., 0.13, 0.65, FRAC_PI_2, 3.95] {
            let lab = Bench::new(M, Wind::STILL, [speed, 0.], angle, 3.)?;
            let shape = lab.relax(M)?;
            for (ruler, law) in [(shape.ruler, ArmLaw::Contracted), (FIXED, ArmLaw::Rigid)] {
                let old = Michelson::new(M, w, 3., 0.5, law)?;
                let optics = lab.light(ruler)?;
                for (i, pair) in optics.legs_seconds().iter().enumerate() {
                    let check = old.observe(angle + i as f64 * FRAC_PI_4)?.a;
                    near(pair[0] * C, check.outward.seconds * C);
                    near(pair[1] * C, check.inward.seconds * C);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn the_blind_interval_contains_the_actual_rigid_speed_and_axis() -> Result {
    for speed in [0., 1e-4, 0.02, 0.23, 0.6, 0.91] {
        for i in 0..25 {
            let theta = 2. * PI * i as f64 / 25.;
            let lab = moving(speed * theta.cos(), speed * theta.sin())?;
            for ticks in [31, 256, 4095] {
                let fit = lab.light(FIXED)?.expose(ticks)?.rigid_fit()?;
                let [lo, hi] = fit.bounds;
                assert!(
                    lo <= speed + 1e-11 && speed <= hi + 1e-11,
                    "{speed} {theta} {fit:?}"
                );
                assert!(lo <= fit.beta + 1e-12 && fit.beta <= hi + 1e-12);
                if let Some(phi) = fit.axis_rad {
                    assert!((0. ..PI).contains(&phi));
                    assert!(
                        angle_distance(theta, phi) <= fit.axis_error_rad + 1e-10,
                        "{theta} {fit:?}"
                    );
                } else {
                    assert_eq!(lo, 0.);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn clock_precision_and_a_blind_orientation_both_matter() -> Result {
    let light = moving(0.02, 0.)?.light(FIXED)?;
    let coarse = light.expose(4095)?.rigid_fit()?;
    let fine = light.expose(65535)?.rigid_fit()?;
    assert_eq!(coarse.axis_rad, None);
    assert!(fine.bounds[0] > 0. && fine.bounds[0] <= 0.02 && 0.02 <= fine.bounds[1]);
    let diagonal = Bench::new(M, Wind::STILL, [0.6, 0.], FRAC_PI_4, 1.)?
        .light(FIXED)?
        .expose(4095)?;
    assert_eq!(diagonal.returns[0], diagonal.returns[2]);
    assert_ne!(diagonal.returns[1], diagonal.returns[3]);
    assert!(diagonal.rigid_fit()?.bounds[0] > 0.59);
    Ok(())
}

#[test]
fn a_change_of_lab_or_overall_size_cannot_be_read_off_the_counter() -> Result {
    let first = moving(0.48, 0.36)?;
    let other = Bench::new(M, Wind::new(0.25, -0.2)?, [0.73, 0.16], 0., 1e-5)?;
    let rotated = Bench::new(M, Wind::STILL, [-0.36, 0.48], FRAC_PI_2, 11.)?;
    for ruler in [FIXED, first.relax(M)?.ruler] {
        let log = first.light(ruler)?.expose(4095)?;
        for bench in [other, rotated] {
            let trial = bench.light(ruler)?;
            assert_ne!(first.light(ruler)?.clock_seconds(), trial.clock_seconds());
            assert_eq!(log, trial.expose(4095)?);
        }
    }
    Ok(())
}

#[test]
fn inversion_changes_single_legs_and_is_invisible_to_reciprocal_echoes() -> Result {
    let b = moving(0.48, 0.36)?;
    let reverse = moving(-0.48, -0.36)?;
    for r in [FIXED, b.relax(M)?.ruler] {
        let front = b.light(r)?;
        let back = reverse.light(r)?;
        for (p, q) in front.legs_seconds().iter().zip(back.legs_seconds()) {
            near(p[0] * C, q[1] * C);
            near(p[1] * C, q[0] * C);
        }
        assert_eq!(front.expose(4095)?, back.expose(4095)?);
    }
    Ok(())
}

#[test]
fn swapping_the_motion_and_a_held_shape_can_fool_the_observer_in_both_directions() -> Result {
    let motion = moving(0.6, 0.)?;
    let rest = moving(0., 0.)?;
    let held = moving(0., 0.6)?.relax(M)?.ruler;
    let matched = motion.relax(M)?.ruler;
    for ticks in [15, 128, 4095, 4096, 65535] {
        let rigid = motion.light(FIXED)?.expose(ticks)?;
        assert_eq!(rigid, rest.light(held)?.expose(ticks)?);
        assert_eq!(
            rest.light(FIXED)?.expose(ticks)?,
            motion.light(matched)?.expose(ticks)?
        );
    }
    Ok(())
}

#[test]
fn a_matched_speed_matters_more_than_a_particular_material_or_length_scale() -> Result {
    for c in [0.5, 1., 1.2] {
        let medium = Material::new(4., 4. * c * c)?;
        for angle in [0., 0.1, 0.47, FRAC_PI_2] {
            let bench = Bench::new(medium, Wind::STILL, [0.48 * c, 0.36 * c], angle, 7.)?;
            let prepared = bench.relax(Material::new(1., c * c)?)?;
            let light = bench.light(prepared.ruler)?;
            near(light.clock_seconds() * C, 7. / (0.8 * c));
            assert_eq!(light.expose(4095)?.returns, [2047; 4]);
            assert_eq!(light.expose(4096)?.returns, [2048; 4]);
        }
    }
    Ok(())
}

#[test]
fn slower_binding_can_reverse_the_inferred_axis() -> Result {
    let lab = moving(0.6, 0.)?;
    for (b, expected_axis) in [(0.8, FRAC_PI_2), (1.25, 0.)] {
        let r = lab.relax(Material::new(1., b * b)?)?.ruler;
        let fit = lab.light(r)?.expose(4095)?.rigid_fit()?;
        let s = 1. - 0.36 / (b * b);
        let apparent = (1. - s.min(0.64) / s.max(0.64)).sqrt();
        assert!(fit.bounds[0] <= apparent && apparent <= fit.bounds[1]);
        assert!(angle_distance(fit.axis_rad.unwrap(), expected_axis) < 1e-6);
    }
    Ok(())
}

#[test]
fn distinct_speeds_break_the_sign_ambiguity_only_when_the_legs_differ() -> Result {
    let slow = Material::new(1., 0.64)?;
    for (v, sign) in [(0., Equal), (0.6, Greater), (-0.6, Less)] {
        let bench = moving(v, 0.)?;
        let body = bench.relax(M)?.ruler;
        let a = bench.exchange(body, M, slow)?.expose(4095)?;
        let b = bench.exchange(body, slow, M)?.expose(4095)?;
        let signs = a.compare(&b)?;
        assert_eq!(signs, [sign, sign, Equal, sign.reverse()]);
        assert_eq!(a.compare(&a)?, [Equal; 4]);
        assert!(a.compare(&bench.light(body)?.expose(15)?).is_err());
    }
    Ok(())
}

#[test]
fn impossible_paths_and_inadequate_counts_are_explicit_failures() -> Result {
    for v in [1., -1.1, f64::NAN] {
        assert!(moving(v, 0.).is_err());
    }
    assert!(Bench::new(M, Wind::STILL, [0.; 2], f64::NAN, 1.).is_err());
    assert!(Bench::new(M, Wind::STILL, [0.; 2], 0., 0.).is_err());
    let b = moving(0.6, 0.)?;
    let slow = Material::new(4., 1.)?;
    assert!(b.relax(slow).is_err());
    assert!(b.exchange(FIXED, M, slow).is_err());
    assert!(b.light(FIXED)?.expose(0).is_err());
    assert!(b.light(FIXED)?.expose(1)?.rigid_fit().is_err());
    assert!(moving(0., 0.95)?.light(FIXED)?.expose(u16::MAX).is_err());
    for returns in [[99, 1, 50, 1], [5, 5, 5, 5], [10, 2, 50, 80]] {
        assert!(Counts {
            ticks: 100,
            returns
        }
        .rigid_fit()
        .is_err());
    }
    Ok(())
}

fn scan(
    b: Bench,
    plate: Ruler,
    other: Material,
    gate: u16,
) -> Result<aether_optics::observer::ColourScan> {
    Ok(aether_optics::observer::ColourScan {
        aa: b.light(plate)?.expose(gate)?,
        ab: b.exchange(plate, M, other)?.expose(gate)?,
        ba: b.exchange(plate, other, M)?.expose(gate)?,
        bb: b.exchange(plate, other, other)?.expose(gate)?,
    })
}

#[test]
fn all_four_paths_recover_speed_without_a_ruler_calibration_or_known_speed_ratio() -> Result {
    let held = moving(0.25, -0.35)?.relax(M)?.ruler;
    for speed in [0., 0.03, 0.3, 0.61] {
        for theta in [0_f64, 0.39, 1.52, 2.83, 4.5, 5.46] {
            let (s, c) = theta.sin_cos();
            let lab = moving(speed * c, speed * s)?;
            for body in [FIXED, lab.relax(M)?.ruler, held] {
                for k in [0.75, 0.89] {
                    let log = scan(lab, body, Material::new(1., k * k)?, 4095)?;
                    let fit = log.fit()?.expect("resolved modes");
                    assert!(
                        fit.bounds[0] <= speed && speed <= fit.bounds[1],
                        "{speed} {k} {fit:?}"
                    );
                    assert!((fit.ratio - k).abs() < 0.003, "{speed} {k} {fit:?}");
                    if speed == 0. {
                        assert!(fit.projection_rad.is_none());
                    } else {
                        let component = |v| {
                            let [x, y] = body.mark(v);
                            c * x + s * y
                        };
                        let projected = component([0., 1.]).atan2(component([1., 0.]));
                        let error = projected - fit.projection_rad.unwrap();
                        assert!(
                            error.sin().atan2(error.cos()).abs()
                                <= fit.projection_error_rad.unwrap() + 1e-12
                        );
                    }
                    let swap = aether_optics::observer::ColourScan {
                        aa: log.bb,
                        ab: log.ba,
                        ba: log.ab,
                        bb: log.aa,
                    }
                    .fit()?
                    .unwrap();
                    near(swap.beta, fit.beta);
                    near(swap.ratio, fit.ratio);
                    assert_eq!(swap.projection_rad, fit.projection_rad);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn the_second_mode_can_also_be_the_faster_one() -> Result {
    let lab = moving(-0.36, 0.48)?;
    let other = Material::new(1., 1.25_f64.powi(2))?;
    let fit = scan(lab, lab.relax(M)?.ruler, other, 4095)?.fit()?.unwrap();
    assert!(fit.bounds[0] < 0.48 && fit.bounds[1] > 0.48);
    assert!((fit.ratio - 0.8).abs() < 0.002);
    assert!((fit.projection_rad.unwrap() - 0.48_f64.atan2(-0.36)).abs() < 0.003);
    Ok(())
}

#[test]
fn identical_modes_missing_counts_and_a_delayed_converter_are_not_a_velocity() -> Result {
    let lab = moving(0.48, 0.36)?;
    let ruler = lab.relax(M)?.ruler;
    assert!(scan(lab, ruler, M, 4095)?.fit()?.is_none());
    let clean = scan(lab, ruler, Material::new(1., 0.64)?, 4095)?;
    let mut wrong = clean;
    wrong.ba.ticks -= 1;
    assert!(wrong.fit().is_err());
    wrong = clean;
    wrong.ab.returns[2] = 0;
    assert!(wrong.fit().is_err());
    wrong = clean;
    wrong.ab.returns[0] /= 2;
    assert!(wrong.fit().is_err());
    wrong = clean;
    std::mem::swap(&mut wrong.ab.returns[1], &mut wrong.ba.returns[1]);
    assert!(wrong.fit().is_err());
    Ok(())
}

#[test]
fn a_second_mode_splits_the_single_mode_aliases() -> Result {
    let still = moving(0., 0.)?;
    let moving_lab = moving(0.6, 0.)?;
    let slow = Material::new(1., 0.64)?;
    let one = scan(still, FIXED, slow, 4095)?;
    let two = scan(moving_lab, moving_lab.relax(M)?.ruler, slow, 4095)?;
    assert_eq!(one.aa, two.aa);
    assert!(one.fit()?.unwrap().bounds[1] < 0.002);
    assert!(two.fit()?.unwrap().bounds[0] > 0.59);
    Ok(())
}

#[test]
fn a_closed_polygon_hides_the_sign_even_when_the_legs_are_all_different() -> Result {
    let still = moving(0., 0.)?;
    let go = moving(0.48, 0.36)?;
    let back = moving(-0.48, -0.36)?;
    let marks = [[1., 0.], [0.9, 0.3], [0.6, 0.8], [-0.32, 0.4]];
    let measure = |lab: Bench, body: Ruler| {
        let [a, b, c, d] = marks.map(|m| body.mark(m));
        lab.circuits(
            body,
            [&[a, b, c, d][..], &[d, c, b, a], &[a, b, d], &[d, b, a]],
            4095,
        )
    };
    let relaxed = go.relax(M)?.ruler;
    for shape in [FIXED, relaxed] {
        let forward = measure(go, shape)?;
        let [a, b, c, d] = forward.returns;
        assert_eq!([a, c], [b, d]);
        assert_ne!(a, c);
        assert_eq!(forward, measure(back, shape)?);
    }
    assert_eq!(measure(go, relaxed)?, measure(still, FIXED)?);
    assert_ne!(measure(go, FIXED)?, measure(still, FIXED)?);
    assert!(go.circuits(FIXED, [&[]; 4], 32).is_err());
    Ok(())
}

#[test]
fn a_local_rigid_edge_can_reveal_anisotropy_on_an_equilibrated_ruler() -> Result {
    let lab = moving(0.6, 0.)?;
    let plate = lab.relax(M)?.ruler;
    let x = plate.mark([1., 0.])[0];
    let same = lab.circuits(
        plate,
        [
            &[[0.9 * x, 0.]],
            &[[1.1 * x, 0.]],
            &[[0., 0.9]],
            &[[0., 1.1]],
        ],
        4095,
    )?;
    let held = lab.circuits(
        plate,
        [
            &[[x - 0.1, 0.]],
            &[[x + 0.1, 0.]],
            &[[0., 0.9]],
            &[[0., 1.1]],
        ],
        4095,
    )?;
    assert_eq!(same.returns, [2275, 1861, 2275, 1861]);
    assert_eq!(held.returns, [2340, 1820, 2275, 1861]);
    Ok(())
}
