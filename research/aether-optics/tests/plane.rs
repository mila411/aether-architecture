use aether_optics::{Material, Plane, PointForce};
use std::f64::consts::{PI, TAU};

#[test]
fn only_the_local_stencil_can_propagate_a_change() {
    let mut p = Plane::new(7, 7).unwrap();
    let mut edge = [0.; 7];
    edge[3] = 1.;
    p.step(&edge).unwrap();
    assert_eq!(p.row(3).unwrap()[1], 0.);
    p.step(&[0.; 7]).unwrap();
    assert_eq!(p.row(3).unwrap()[1], Plane::COURANT.powi(2));
    assert_eq!(p.row(4).unwrap()[1], 0.);
    p.step(&[0.; 7]).unwrap();
    assert_eq!(p.row(4).unwrap()[1], p.row(2).unwrap()[1]);
    assert_eq!(p.row(4).unwrap()[1], p.row(3).unwrap()[2]);
    assert!(p.row(3).unwrap()[2] > 0.);
    assert_eq!(p.row(3).unwrap()[3], 0.);
    assert_eq!(p.row(7), None);
}

#[test]
fn invalid_plane_drives_cannot_change_the_field() {
    assert!(Plane::new(usize::MAX, 5).is_err());
    assert!(Plane::new(2, 3).is_err());
    let mut p = Plane::new(3, 3).unwrap();
    for invalid in [&[][..], &[1., 0., 0.], &[0., 1., 1.], &[0., f64::NAN, 0.]] {
        assert!(p.step(invalid).is_err());
    }
    assert_eq!(p.row(1).unwrap(), &[0., 0., 0.]);
}

// A y-independent smooth pulse has a known translating solution. The center
// row is too far from all other boundaries for even a stencil path to return.
fn rms_error(ppw: usize) -> f64 {
    fn pulse(t: f64) -> f64 {
        if (0.0..=2.0).contains(&t) {
            (PI * t / 2.).sin().powi(4) * (TAU * t).cos()
        } else {
            0.
        }
    }
    let n = ppw * 3;
    let h = n * 2 + 3;
    let mut plane = Plane::new(n + 2, h).unwrap();
    let mut edge = vec![0.; h];
    for step in 1..=n {
        edge[1..h - 1].fill(pulse(step as f64 * Plane::COURANT / ppw as f64));
        plane.step(&edge).unwrap();
    }
    let error: f64 = plane.row(h / 2).unwrap()[..n]
        .iter()
        .enumerate()
        .map(|(x, &e)| (e - pulse(2. - x as f64 / ppw as f64)).powi(2))
        .sum();
    (error / n as f64).sqrt()
}

#[test]
fn refining_a_plane_wave_converges_to_the_delayed_input() {
    let coarse = rms_error(12);
    let medium = rms_error(24);
    let fine = rms_error(48);
    println!("RMS error (12,24,48 cells/wavelength) = {coarse:.8}, {medium:.8}, {fine:.8}");
    assert!(coarse > 3.5 * medium && medium > 3.5 * fine && fine < 0.002);
}

#[test]
fn point_forces_add_locally_and_do_not_require_an_observer() {
    let dense = Material::new(2., 1.).unwrap();
    let mut world = Plane::from_fn(
        31,
        23,
        |x, _| if x >= 15 { dense } else { Material::REFERENCE },
    )
    .unwrap();
    let source = PointForce {
        x: 15,
        y: 10,
        value: 1.,
    };
    let opposite = PointForce {
        value: -1.,
        ..source
    };
    world.advance(&[source, opposite]).unwrap();
    assert_eq!(world.energy(), 0.);
    world.advance(&[source, source]).unwrap();
    let at_source = world.at(15, 10).unwrap();
    assert_eq!(at_source.material, dense);
    assert_eq!(at_source.displacement, world.time_step().powi(2));
    assert_eq!(at_source.velocity, world.time_step());
    for _ in 0..3 {
        world.advance(&[]).unwrap();
    }
    assert_eq!(world.tick(), 5);
    assert_eq!(world.at(11, 10).unwrap().displacement, 0.);
    world.advance(&[]).unwrap();
    assert!(world.at(11, 10).unwrap().displacement > 0.);
    let flow = world.face_flux((12, 10), (11, 10)).unwrap();
    assert!(flow > 0.);
    assert_eq!(world.face_flux((11, 10), (12, 10)), Some(-flow));
    assert_eq!(world.face_flux((11, 10), (12, 11)), None);
    assert_eq!(world.face_flux((11, 10), (11, 10)), None);
    assert_eq!(world.at(usize::MAX, 0), None);
    assert_eq!(world.face_flux((0, 0), (0, usize::MAX)), None);
}

#[test]
fn a_bad_source_cannot_advance_the_clock_or_partially_emit() {
    let mut p = Plane::new(7, 9).unwrap();
    let force = PointForce {
        x: 3,
        y: 5,
        value: 2.,
    };
    for (x, y, value) in [
        (0, 2, 1.),
        (6, 1, 0.),
        (1, 8, 2.),
        (usize::MAX, 2, 0.),
        (1, 1, f64::NAN),
        (2, 2, f64::INFINITY),
    ] {
        assert!(p.advance(&[force, PointForce { x, y, value }]).is_err());
        assert_eq!(p.tick(), 0);
        assert_eq!(p.energy(), 0.);
    }
    p.advance(&[force]).unwrap();
    assert_eq!(p.at(3, 5).unwrap().displacement, 2. * p.time_step().powi(2));
}

#[test]
fn a_closed_inhomogeneous_world_conserves_energy_after_emission() {
    // Curved interface, a graded exterior, two interior emitters and many
    // echoes from the fixed outer boundary. No time averaging or damping.
    let mut p = Plane::from_fn(39, 29, |x, y| {
        if x.abs_diff(20).pow(2) + y.abs_diff(13).pow(2) <= 7 * 7 {
            Material::new(2.25, 0.8).unwrap()
        } else {
            Material::new(1. + (x as f64) / 50., 1. + (y as f64) / 30.).unwrap()
        }
    })
    .unwrap();
    p.advance(&[
        PointForce {
            x: 5,
            y: 15,
            value: 2.,
        },
        PointForce {
            x: 22,
            y: 13,
            value: -1.,
        },
    ])
    .unwrap();
    let initial = p.energy();
    assert!(initial > 0.);
    for _ in 0..400 {
        p.advance(&[]).unwrap();
        assert!((p.energy() / initial - 1.).abs() < 1e-12);
    }
}

// A useful consequence of symmetric face forces is reciprocity of the
// force-to-displacement response, even with different local masses.
#[test]
fn exchanging_source_and_observer_preserves_the_impulse_response() {
    let world = || {
        Plane::from_fn(29, 19, |x, y| {
            if x + 2 * y < 33 {
                Material::REFERENCE
            } else {
                Material::new(1.4 + x as f64 / 50., 0.7 + y as f64 / 30.).unwrap()
            }
        })
        .unwrap()
    };
    let mut forward = world();
    let mut reverse = world();
    let a = PointForce {
        x: 7,
        y: 8,
        value: 1.,
    };
    let b = PointForce {
        x: 22,
        y: 13,
        value: 1.,
    };
    forward.advance(&[a]).unwrap();
    reverse.advance(&[b]).unwrap();
    let mut peak = 0_f64;
    for _ in 0..150 {
        let u = forward.at(b.x, b.y).unwrap().displacement;
        let v = reverse.at(a.x, a.y).unwrap().displacement;
        assert!((u - v).abs() < 1e-12);
        peak = peak.max(u.abs());
        forward.advance(&[]).unwrap();
        reverse.advance(&[]).unwrap();
    }
    assert!(peak > 1e-3);
}
