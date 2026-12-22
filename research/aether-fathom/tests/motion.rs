#![forbid(unsafe_code)]
use aether_fathom::{observe::*, *};
use std::f64::consts::PI;
fn prepared(law: Law) -> Line {
    let mut a = Line::new(law, 200);
    let k = Kick {
        rate: 3.,
        tilt: 1.,
        radius: 4.,
    };
    a.prepare(|x| k.at(x));
    a
}
#[test]
fn a_ridge_is_neither_net_winding_nor_total_energy() {
    let mut a = Line::new(Law::new(0.25), 4);
    a.sites[1].q = PI + 0.1;
    a.sites[2].q = PI + 0.1;
    a.sites[6].q = -PI - 0.1;
    let r = ridge(&a);
    assert_eq!((r.islands, r.width), (2, 0.5));
    assert_eq!(well(-PI), 0);
    assert_eq!(well(PI), 1);
    let mut b = Line::new(a.law(), 4);
    let drive = -b.set_rate(4, (2. * a.energy() / a.law().h).sqrt());
    assert!((a.energy() - drive).abs() < 1e-12);
    assert_eq!(ridge(&b).islands, 0);
}
#[test]
fn clamped_chain_is_reversible_and_local() {
    let mut a = prepared(Law::new(0.1));
    let start = a.clone();
    assert!(a.clearance() > 1.);
    for _ in 0..32 {
        a.step();
    }
    assert!(a.sites[..120].iter().all(|v| *v == Rotor::default()));
    for v in &mut a.sites {
        v.p = -v.p
    }
    for _ in 0..32 {
        a.step();
    }
    for (x, y) in a.sites.iter().zip(start.sites) {
        assert!((x.q - y.q).abs() + (x.p + y.p).abs() < 1e-11)
    }
}
#[test]
fn damped_motion_and_taken_work_are_separate() {
    let mut a = prepared(Law {
        drag: 0.1,
        ..Law::new(0.1)
    });
    let initial = a.energy();
    let work = a.set_rate(a.origin(), 0.);
    assert!((work - 0.45).abs() < 1e-14);
    let heat: f64 = (0..240).map(|_| a.step()).sum();
    assert!(heat > 1.);
    assert!((initial - a.energy() - heat - work).abs() < 0.01);
}
#[test]
fn signed_tilt_reflects_the_whole_motion() {
    let mut a = prepared(Law::new(0.2));
    let mut b = a.clone();
    b.sites.reverse();
    for _ in 0..400 {
        a.step();
        b.step();
    }
    b.sites.reverse();
    assert_eq!(a, b);
}
