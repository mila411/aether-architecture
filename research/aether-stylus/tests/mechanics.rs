#![forbid(unsafe_code)]
use aether_stylus::{
    bench::{Fixture, Material, MARK},
    Joint, State, Tap,
};
fn setup() -> Fixture {
    Fixture::fall(Material::new(1., 16., 0.3125, 512., 0.25))
}
#[test]
fn split_preserves_mass_momentum_and_energy_and_has_no_stored_bias() {
    let (joint, s) = setup().build(4).unwrap();
    let m = joint.instrument();
    assert_eq!(m.masses(), [1., 1., 1., 7.]);
    for p in s {
        assert_eq!(m.momentum(&p), 0.);
        assert_eq!(m.reader.stop_energy(&p), 0.);
        assert_eq!(p.v[2], p.v[3]);
        assert!(m.store(&p) > 0.);
        assert!((m.energy(&p) - m.core(&p) - m.store(&p)).abs() < 1e-23);
        assert!((m.energy(&p) / (MARK * MARK) - 3.890584598484565).abs() < 2e-14)
    }
    let mut z = m;
    z.reader.mass = 8.;
    assert!(Joint::new(z, 256, [0.; 2]).is_err());
    z.reader.mass = f64::NAN;
    assert!(Joint::new(z, 256, [0.; 2]).is_err());
    assert!(Joint::new(m, 256, [0., -1.]).is_err());
}
#[test]
fn a_loaded_jaw_cannot_be_erased_by_opening_it() {
    let (mut joint, [mut s, _]) = setup().build(4).unwrap();
    for _ in 0..32 {
        joint.advance(&mut s, [0.; 2]).unwrap();
    }
    assert!(joint.instrument().reader.stop_energy(&s) > 0.);
    assert!(joint.open(&s).is_err());
    assert_eq!(joint.instrument().reader.stiffness, 512.);
    for _ in 32..54 {
        joint.advance(&mut s, [0.; 2]).unwrap();
    }
    let w = joint.instrument().energy(&s);
    joint.open(&s).unwrap();
    assert_eq!(joint.instrument().energy(&s), w)
}
#[test]
fn all_dry_faces_and_both_stops_balance_with_a_powered_port() {
    let mut faces = [0; 27];
    let mut contact = [0; 3];
    for tap in [Tap::Hand, Tap::Ruler, Tap::Centre] {
        let mut m = setup().mount(tap).build(4).unwrap().0.instrument();
        m.reader.offset = 0.;
        let j = Joint::new(m, 256, [2., 4.]).unwrap();
        for h in -3..=3 {
            for r in -3..=3 {
                for d in [-0.3, -0.1, -0.002, 0., 0.002, 0.1, 0.3] {
                    for x in [-0.26, 0., 0.26] {
                        let v = [h as f64 * 0.1, r as f64 * 0.1, d, 0.].map(|v| v * MARK);
                        let mut s = State {
                            v,
                            y: [0., 0., x * MARK],
                        };
                        let old = s;
                        let w = j.advance(&mut s, [0.01 * MARK, -0.02 * MARK]).unwrap();
                        let mut code = 0;
                        for i in 0..3 {
                            code = code * 3
                                + if s.v[i] == s.v[3] {
                                    0
                                } else if s.v[i] > s.v[3] {
                                    1
                                } else {
                                    2
                                }
                        }
                        faces[code] += 1;
                        contact[if w.touch > 0. {
                            2
                        } else if w.touch < 0. {
                            0
                        } else {
                            1
                        }] += 1;
                        assert!((m.momentum(&s) - m.momentum(&old) - w.impulse).abs() < 1e-19);
                        assert!(
                            w.error.abs() < 1e-22
                                && w.force_error < 1e-17
                                && w.core_error.abs() < 1e-22
                        );
                        assert!(w.heat() >= 0. && w.numerical >= 0.);
                    }
                }
            }
        }
    }
    assert!(faces.iter().all(|v| *v > 0), "{faces:?}");
    assert!(contact.iter().all(|v| *v > 0))
}
#[test]
fn touching_and_reading_do_not_require_a_laboratory_origin() {
    let (j, [mut s, _]) = setup().build(4).unwrap();
    let mut t = s;
    let u = 1. / 4096.;
    t.v = t.v.map(|v| v + u);
    for _ in 0..700 {
        let a = j.advance(&mut s, [0.; 2]).unwrap();
        let b = j.advance(&mut t, [0.; 2]).unwrap();
        for i in 0..3 {
            assert!((t.y[i] - s.y[i]).abs() < 1e-16)
        }
        assert!((a.tip - b.tip).abs() < 1e-21);
        assert!((a.heel - b.heel).abs() < 1e-21);
        let m = j.instrument();
        assert!((m.store(&t) - m.store(&s)).abs() < 1e-20);
        assert!((m.energy(&s) - m.core(&s) - m.store(&s)).abs() < 1e-22)
    }
}
#[test]
fn exchanging_the_mount_reflects_the_secondary_record() {
    let (a, [mut s, _]) = setup().build(4).unwrap();
    let (b, [_, mut t]) = setup().mount(Tap::Ruler).build(4).unwrap();
    for _ in 0..800 {
        a.advance(&mut s, [0.; 2]).unwrap();
        b.advance(&mut t, [0.; 2]).unwrap();
        assert!((t.gap() - s.gap()).abs() < 1e-17);
        assert!((t.y[2] + s.y[2]).abs() < 1e-17);
    }
}
