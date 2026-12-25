#![forbid(unsafe_code)]
use aether_undertow::rotor::{Material, Medium, ETA};

#[test]
fn empty_rotors_wait_through_darkness_then_move_in_different_places() {
    for sign in [1, -1] {
        let mut m = Medium::new(sign, 12, 32, Material::default()).unwrap();
        let e = 0.5 + ETA * ETA;
        for j in 0..=64 {
            let b = m.budget();
            assert!((b.total() - e).abs() < 8e-14);
            if j <= 32 {
                assert_eq!(b.mechanical, 0.)
            }
            if j == 32 {
                assert!(b.max_light < 1e-14);
                assert!((b.internal - e).abs() < 8e-14)
            }
            if j == 40 {
                let x = if sign == 1 { 0 } else { m.width() / 2 };
                assert!(m.rotors()[x].radius() > 1e-3);
                assert_eq!(m.rotors()[m.width() / 2 - x].radius(), 0.);
            }
            if j < 64 {
                m.advance().unwrap()
            }
        }
    }
}

#[test]
fn rate_and_direction_counts_can_change_independently() {
    for (d, r) in [(8, 32), (16, 32), (12, 64), (13, 48)] {
        let mut m = Medium::new(1, d, r, Material::default()).unwrap();
        let start = m.clone();
        for _ in 0..r * 2 {
            m.advance().unwrap()
        }
        assert!(m.budget().optical > 1e-12);
        m.reverse();
        for _ in 0..r * 2 {
            m.advance().unwrap()
        }
        m.reverse();
        assert!(m.separation(&start).unwrap() < 3e-13);
    }
}

#[test]
fn motor_gives_some_motion_back_and_changes_the_next_dark_frame() {
    let mut m = Medium::new(1, 16, 32, Material::default()).unwrap();
    let mut free = Medium::new(
        1,
        16,
        32,
        Material {
            gain: 0.,
            ..Material::default()
        },
    )
    .unwrap();
    let mut high: f64 = 0.;
    for _ in 0..64 {
        m.advance().unwrap();
        free.advance().unwrap();
        high = high.max(m.budget().mechanical);
    }
    let b = m.budget();
    assert!(b.mechanical > 5e-7 && b.mechanical < 0.9 * high);
    assert!(free.budget().max_light < 1e-14);
    assert!(b.max_light > 1e-6 && b.max_light < 1e-4);
    assert!(m.separation(&free).unwrap() > 1e-3);
}

#[test]
fn a_rotor_without_restoring_motion_creates_a_dc_component() {
    let mut m = Medium::new(
        1,
        12,
        32,
        Material {
            frequency: 0.,
            ..Material::default()
        },
    )
    .unwrap();
    let mut mean = 0.;
    for _ in 0..64 {
        m.advance().unwrap();
        let now = m.light().iter().sum::<f64>() / m.width() as f64;
        assert!(now >= mean - 5e-14);
        mean = now;
    }
    assert!(mean > 1e-6);
    assert!(m.rotors().iter().all(|r| r.q == 0. && r.p <= 0.))
}

#[test]
fn an_inappropriate_material_can_prevent_a_common_dark_present() {
    let mut m = Medium::new(
        1,
        12,
        32,
        Material {
            anisotropy: -0.25,
            ..Material::default()
        },
    )
    .unwrap();
    for _ in 0..32 {
        m.advance().unwrap()
    }
    assert!(m.budget().mechanical > 0.);
    assert!(m.budget().max_light > 1e-7);
}

#[test]
fn unsupported_grids_fail_before_allocation() {
    for (pol, n, r) in [
        (0, 8, 32),
        (1, 3, 32),
        (-1, 32, 10000),
        (1, usize::MAX, usize::MAX),
    ] {
        assert!(Medium::new(pol, n, r, Material::default()).is_err());
    }
    assert!(Medium::new(
        1,
        16,
        32,
        Material {
            gain: f64::NAN,
            ..Material::default()
        }
    )
    .is_err());
}

#[test]
fn an_underresolved_mesh_can_supply_a_second_light_of_its_own() {
    for n in 4..=9 {
        let mat = Material {
            gain: 0.,
            ..Material::default()
        };
        let mut plus = Medium::new(1, n, 16, mat).unwrap();
        let mut minus = Medium::new(-1, n, 16, mat).unwrap();
        for _ in 0..16 {
            plus.advance().unwrap();
            minus.advance().unwrap()
        }
        let gap = (0..plus.width())
            .map(|i| (plus.density(i) - minus.density(i)).abs())
            .fold(0., f64::max);
        assert!((gap - if n == 4 { ETA } else { 0. }).abs() < 1e-14);
        for _ in 0..16 {
            plus.advance().unwrap()
        }
        let expected = if n == 4 || n == 6 { ETA } else { 0. };
        assert!((plus.budget().max_light - expected).abs() < 1e-14)
    }
}
