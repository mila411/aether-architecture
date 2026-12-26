#![forbid(unsafe_code)]
use aether_reed::aperture::{supply, Aperture, Spot};

#[test]
fn the_aperture_spends_one_closure_only() {
    let a = Aperture {
        spot: Spot::Right,
        strips: 33,
        steps: 128,
        gap: 1.,
    };
    let e = supply(128).unwrap();
    assert!(e > 0.16 && e < 0.18);
    let b = a.project(e).unwrap();
    assert!(b.residual.abs() < 1e-12 && b.heat > 0. && b.stored > 0.);
    let opposite = Aperture {
        spot: Spot::Left,
        ..a
    }
    .project(e)
    .unwrap();
    for i in 0..4 {
        let d = b.direction(i, 512, false).unwrap();
        let r = opposite.direction(i, 512, false).unwrap();
        assert!(d.mean_sine > 0.1 && (d.mean_sine + r.mean_sine).abs() < 1e-12);
        assert!(b.direction(i, 512, true).unwrap().mean_sine.abs() < 1e-12);
    }
    assert!(b.openings[24].delay > 0.2 && b.openings[8].delay < 0.001);
}

#[test]
fn symmetry_is_different_from_a_single_maximum() {
    let a = Aperture {
        spot: Spot::Center,
        strips: 33,
        steps: 128,
        gap: 0.5,
    };
    let e = supply(128).unwrap();
    let s = a.project(e).unwrap();
    let high = s.direction(3, 512, false).unwrap();
    assert!(high.mean_sine.abs() < 1e-12 && high.peak_angle.is_none());
    for spot in [Spot::Dump, Spot::Clamp] {
        let b = Aperture { spot, ..a }.project(e).unwrap();
        assert!(b.direction(1, 512, false).unwrap().mean_sine.abs() < 1e-12);
        assert!(b.residual.abs() < 1e-12);
    }
    assert!(Aperture { gap: 0.1, ..a }.project(e).is_err());
    assert!(s.direction(4, 1024, false).is_none());
    assert!(s.flux(0, f64::NAN, false).is_none());
}
