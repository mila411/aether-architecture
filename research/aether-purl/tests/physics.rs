#![forbid(unsafe_code)]
use aether_loom::{Line, Motion};
use aether_purl::{
    lab::{advance, observe, thermal, Ring},
    Control, Local, Medium, Sea,
};
fn bent() -> Ring {
    let mut w = thermal(157, 0.05);
    w.line.0[3].x -= 2.;
    w.line.0[4].x -= 2.;
    w.line.0[12].x += 4.;
    w.line.0[3].a -= 1.;
    w.line.0[5].a += 1.;
    w.wave[5].p += 1.;
    w.wave[3].p -= 1.;
    w
}

#[test]
fn at_rest_there_is_no_visitor_or_force() {
    let w = Ring::resting(Line::straight());
    let mut x = w;
    advance(Medium::usual(64), &mut x, 640);
    assert_eq!(x, w);
    assert_eq!(x.local(4).side(), 0);
    assert_eq!(x.local(4).force(Medium::usual(64)), 0.);
}
#[test]
fn detached_limit_recovers_loom_exactly() {
    let mut w = bent();
    let mut v = w.line;
    let old = Motion::new(0.25, 64).unwrap();
    let new = Medium::new(0.25, 1., 0., 64).unwrap();
    for _ in 0..128 {
        old.step(&mut v);
        new.step(&mut w);
        assert_eq!(v, w.line);
    }
}
#[test]
fn the_third_wave_can_gain_while_the_balance_closes() {
    let m = Medium::usual(128);
    let mut w = bent();
    let e = w.energy();
    let t = w.third();
    let p = w.sums();
    let mut into = 0.;
    for _ in 0..128 {
        let mut other = w;
        m.step(&mut other);
        let k = m.measure(&mut w, Control::Free);
        assert_eq!(w, other);
        assert_eq!(k.external, 0.);
        into += k.into.iter().sum::<f64>();
    }
    assert!(into > 0.01, "{into}");
    assert!((w.energy() - e).abs() < 1e-8);
    assert!((w.third() - t - into).abs() < 1e-8);
    for (a, b) in p.into_iter().zip(w.sums()) {
        assert!((a - b).abs() < 1e-12);
    }
}
#[test]
fn the_one_way_control_is_not_free() {
    let m = Medium::usual(128);
    for mode in [Control::Detached(4), Control::Driven(4)] {
        let mut w = bent();
        let start = w.energy();
        let mut work = 0.;
        for _ in 0..128 {
            let pay = m.measure(&mut w, mode);
            if mode == Control::Detached(4) {
                assert_eq!(pay.into[4], 0.);
            }
            work += pay.external;
        }
        assert_eq!(mode == Control::Driven(4), work.abs() > 0.01);
        assert!((w.energy() - start - work).abs() < 1e-8);
    }
}
#[test]
fn reversal_and_rotation_leave_no_date_or_address() {
    let m = Medium::usual(64);
    let w = bent();
    let mut a = w;
    let mut b = w.rotated(11);
    advance(m, &mut a, 192);
    advance(m, &mut b, 192);
    assert_eq!(a.rotated(11), b);
    a.reverse();
    advance(m, &mut a, 192);
    a.reverse();
    assert!(w.distance(&a) < 1e-12);
}
#[test]
fn one_current_triple_matches_bend_and_exchange() {
    let m = Medium::usual(1024);
    let w = bent();
    let here = w.local(4);
    assert_eq!(here, Local::from_values(here.values()));
    let mut z = w;
    z.wave[6].p += 2.;
    z.line.0[5].x += 5.;
    assert_eq!(here, z.local(4));
    let mut a = w;
    let mut b = w;
    b.reverse();
    let plus = m.measure(&mut a, Control::Free);
    let minus = m.measure(&mut b, Control::Free);
    assert!(((plus.into[4] - minus.into[4]) / (2. * m.dt()) - here.power(m)).abs() < 1e-5);
    for i in 0..16 {
        assert_eq!(
            w.local(i).side(),
            w.line.bend(i).shape().map_or(0, |s| s.side)
        );
    }
}
#[test]
fn a_compression_can_speak_without_a_memory() {
    let m = Medium::usual(64);
    let mut w = Sea::resting(Line::<12>::straight());
    w.line.0[0].x = -2.;
    w.line.0[1].x = -2.;
    w.line.0[8].x = 4.;
    let mut t = 0.;
    let (h, _) = observe(m, w, 160, |_, s, _| t = s.third());
    assert!(t > 1e-3);
    assert!(h.first.is_none());
}
#[test]
fn resolution_and_material_checks() {
    for (a, b, g, r) in [
        (0., 1., 1., 32),
        (1., 0., 1., 32),
        (1., 1., 9., 32),
        (f64::NAN, 1., 1., 32),
        (1., 1., 1., 4),
    ] {
        assert!(Medium::new(a, b, g, r).is_err());
    }
}
