use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use aether_optics::{Detector, Field, Line, Sample};

const DARK: Field = Field::ZERO;
const Y: Field = Field { y: 1., z: 0. };
const Z: Field = Field { y: 0., z: 1. };

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-12 * expected.abs().max(1.0),
        "{actual} != {expected}"
    );
}

#[test]
fn after_the_source_is_gone_a_new_observer_can_still_see_the_front() {
    fn observe_from(join: usize, x: usize) -> Vec<usize> {
        // J8 scales a cell to a light-ms. The first step establishes time zero.
        let mut world = Line::new(256).unwrap();
        world.step(Y, DARK).unwrap();
        let mut arrivals = Vec::new();
        for t in 0..=256 {
            if t >= join && world.at(x).unwrap().electric() != DARK {
                arrivals.push(t);
            }
            world.step(DARK, DARK).unwrap();
        }
        assert_eq!(world.energy(), 0.);
        arrivals
    }
    assert_eq!(observe_from(50, 100), [100]);
    assert_eq!(observe_from(100, 100), [100]); // probe available at this sample
    assert!(observe_from(150, 100).is_empty());
    assert_eq!(observe_from(150, 200), [200]);
    assert!(observe_from(201, 200).is_empty());
}

#[test]
fn front_speed_and_open_ends_are_exact_in_both_directions() {
    let mut line = Line::new(23).unwrap();
    line.step(Y, Z).unwrap();
    for n in 0..=23 {
        for x in 0..23 {
            let sample = line.at(x).unwrap();
            assert_eq!(sample.right, if x == n { Y } else { DARK });
            assert_eq!(sample.left, if 22 - x == n { Z } else { DARK });
        }
        line.step(DARK, DARK).unwrap();
    }
}

#[test]
fn electric_node_does_not_destroy_the_magnetic_field_or_the_pulses() {
    let mut line = Line::new(9).unwrap();
    line.step(Y, Y.scaled(-1.)).unwrap();
    for n in 1..=8 {
        line.step(DARK, DARK).unwrap();
        assert_eq!(line.energy(), 2.);
        if n == 4 {
            let center = line.at(4).unwrap();
            assert_eq!(center.electric(), DARK);
            assert_eq!(center.magnetic_c(), Z.scaled(2.));
            assert_eq!(center.flux(), 0.);
            assert_eq!(center.energy(), 2.);
        }
    }
    assert_eq!(line.at(0).unwrap().electric(), Y.scaled(-1.));
    assert_eq!(line.at(8).unwrap().electric(), Y);
}

#[test]
fn flux_and_energy_match_the_full_transverse_fields() {
    let sample = Sample {
        right: Field { y: -1.4, z: 0.6 },
        left: Field { y: 0.2, z: -3.6 },
    };
    let e = sample.electric();
    let b = sample.magnetic_c();
    close(sample.energy(), (e.norm_squared() + b.norm_squared()) / 2.);
    close(sample.flux(), e.y * b.z - e.z * b.y);
}

#[test]
fn measured_intensity_matches_coherent_interference_over_a_cycle() {
    const PERIOD: usize = 48;
    for (phase, expected) in [
        (0., 121.),
        (FRAC_PI_4, 101. + 10. * 2f64.sqrt()),
        (FRAC_PI_2, 101.),
        (PI, 81.),
    ] {
        let mut line = Line::new(6).unwrap();
        let mut probe = Detector::new(PERIOD, None, 200.).unwrap();
        for t in 0..PERIOD + 5 {
            let angle = TAU * t as f64 / PERIOD as f64;
            let pair = Y.scaled(2f64.sqrt() * (10. * angle.cos() + (angle + phase).cos()));
            line.step(pair, DARK).unwrap();
            if t >= 5 {
                let output = probe.observe(line.at(5).unwrap().electric()).unwrap();
                if t == PERIOD + 4 {
                    close(output.unwrap().reading, expected);
                } else {
                    assert_eq!(output, None);
                }
            }
        }
    }
}

#[test]
fn projection_precedes_squaring_and_saturation_follows_integration() {
    let mut probe = Detector::new(2, Some(FRAC_PI_4), 1.5).unwrap();
    assert_eq!(probe.observe(Y + Z).unwrap(), None);
    let gate = probe.observe(Y + Z.scaled(-1.)).unwrap().unwrap();
    close(gate.reading, 1.);
    assert!(!gate.saturated);
    assert_eq!(probe.observe(Y + Z).unwrap(), None);
    let gate = probe.observe(Y + Z).unwrap().unwrap();
    close(gate.mean_square, 2.);
    assert_eq!(gate.reading, 1.5);
    assert!(gate.saturated);
}

#[test]
fn saturation_is_local_and_does_not_remove_the_original_light() {
    // The entire train is already inside the line before observation starts.
    let mut line = Line::new(13).unwrap();
    for t in 0..9 {
        let glare = if (3..6).contains(&t) {
            Z.scaled(10.)
        } else {
            DARK
        };
        line.step(Y + glare, DARK).unwrap();
    }
    let mut bare = Detector::new(3, None, 4.).unwrap();
    let mut filtered = Detector::new(3, Some(0.), 4.).unwrap();
    for gate in 0..3 {
        for i in 0..3 {
            line.step(DARK, DARK).unwrap();
            let e = line.at(9).unwrap().electric();
            let a = bare.observe(e).unwrap();
            let b = filtered.observe(e).unwrap();
            if i == 2 {
                let a = a.unwrap();
                assert_eq!(a.mean_square, if gate == 1 { 101. } else { 1. });
                assert_eq!(a.reading, if gate == 1 { 4. } else { 1. });
                assert_eq!(a.saturated, gate == 1);
                assert_eq!(b.unwrap().reading, 1.);
            }
        }
    }
}

#[test]
fn a_matched_absorber_only_attenuates_during_travel() {
    for cells in [8, 16, 64, 128] {
        let dx = 1. / cells as f64;
        let mut line = Line::with_gain(cells + 1, (-0.3 * dx).exp()).unwrap();
        line.step(Y, DARK).unwrap();
        for _ in 0..cells {
            line.step(DARK, DARK).unwrap();
        }
        close(line.at(cells).unwrap().electric().y, (-0.3f64).exp());
        close(line.energy(), (-0.6f64).exp());
    }
}

#[test]
fn two_synchronous_regions_agree_with_one_medium_even_during_interference() {
    let mut whole = Line::new(37).unwrap();
    let mut a = Line::new(16).unwrap();
    let mut b = Line::new(21).unwrap();
    for n in 0..300 {
        // Capture both sides of the seam at tick n before either region advances.
        let from_a = a.at(15).unwrap().right;
        let from_b = b.at(0).unwrap().left;
        let p = Y.scaled((0.15 * n as f64).sin()) + Z;
        let q = Z.scaled((0.32 * n as f64).cos()) + Y;
        whole.step(p, q).unwrap();
        a.step(p, from_b).unwrap();
        b.step(from_a, q).unwrap();
        for x in 0..37 {
            assert_eq!(whole.at(x), if x < 16 { a.at(x) } else { b.at(x - 16) });
        }
    }
}

#[test]
fn invalid_values_do_not_advance_the_world_or_corrupt_an_exposure() {
    assert!(Line::new(1).is_err());
    assert!(Line::new(usize::MAX).is_err());
    for bad in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert!(Line::with_gain(2, bad).is_err());
    }
    let mut line = Line::new(2).unwrap();
    assert!(line.step(Field { y: f64::NAN, z: 1. }, DARK).is_err());
    assert_eq!(line.tick(), 0);
    assert_eq!(line.at(2), None);
    assert!(Detector::new(0, None, 1.).is_err());
    assert!(Detector::new(1, Some(f64::NAN), 1.).is_err());
    assert!(Detector::new(1, None, 0.).is_err());
    let mut probe = Detector::new(2, None, 4.).unwrap();
    probe.observe(Y).unwrap();
    assert!(probe.observe(Y.scaled(f64::MAX)).is_err());
    assert_eq!(probe.observe(Y).unwrap().unwrap().reading, 1.);
}

#[test]
fn every_tick_accounts_for_input_output_and_absorption() {
    for gain in [0., 0.9, 1.] {
        let mut line = Line::with_gain(13, gain).unwrap();
        for t in 1..100 {
            let incoming = [Y.scaled((t as f64).sin()), Z.scaled((0.1 * t as f64).cos())];
            let escaped =
                line.at(12).unwrap().right.norm_squared() + line.at(0).unwrap().left.norm_squared();
            let injected = incoming.iter().map(|f| f.norm_squared()).sum::<f64>();
            let expected = (line.energy() - escaped) * gain * gain + injected;
            line.step(incoming[0], incoming[1]).unwrap();
            close(line.energy(), expected);
        }
    }
}
