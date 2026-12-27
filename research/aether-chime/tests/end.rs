#![forbid(unsafe_code)]
use aether_chime::{end::End, line::Line};

#[test]
fn limiting_ends_take_or_give_back_the_whole_wave() {
    for (law, sign) in [
        (End::MATCHED, 0.),
        (End::Fixed, -1.),
        (End::new(0., 0., 0.), 1.),
    ] {
        let mut body = law.at_rest().unwrap();
        for a in [0.5, -1., 0.] {
            let s = body.accept(a, 1. / 128.).unwrap();
            assert_eq!(s.outgoing, sign * a);
            assert_eq!(s.removed, (1. - sign * sign) * a * a / 128.);
            assert_eq!(body.stored(), 0.);
        }
    }
}
#[test]
fn ringing_is_paid_for_by_the_previous_pulse() {
    for drag in [0., 0.25, 1.] {
        let mut b = End::new(0.125, 4., drag).at_rest().unwrap();
        let n = 256;
        let h = 1. / n as f64;
        let mut sent = 0.;
        let mut dark = 0.;
        let mut store = 0.;
        for k in 0..(6 * n) {
            if k == n / 4 {
                store = b.stored();
            }
            let a = if k < n / 4 { 1. } else { 0. };
            let s = b.accept(a, h).unwrap();
            assert!((s.velocity - a - s.outgoing).abs() < 1e-15);
            if k >= n / 4 {
                dark += h * s.outgoing.powi(2);
            }
            sent += h * s.outgoing.powi(2);
        }
        assert!(dark > 1e-3 && dark <= store + 1e-13);
        assert!((sent + b.removed() + b.stored() - 0.25).abs() < 1e-13);
        assert_eq!(b.removed() > 0., drag > 0.);
    }
}
#[test]
fn unclutching_leaves_reversible_energy_in_place() {
    let mut b = End::new(0.1, 1., 1.).at_rest().unwrap();
    b.accept(0.9, 0.125).unwrap();
    let u = b.stored();
    let spent = b.removed();
    b.uncouple();
    assert_eq!(u, b.stored());
    assert_eq!(b.accept(0., 0.125).unwrap().removed, 0.);
    assert_eq!(spent, b.removed());
    let copy = b;
    assert!(b.accept(f64::NAN, 0.125).is_err());
    assert!(b.accept(0., -0.01).is_err());
    assert_eq!(copy, b);
    for law in [
        End::new(-0.1, 1., 1.),
        End::new(0., 1., 1.),
        End::new(1., 0., -1.),
    ] {
        assert!(law.at_rest().is_err())
    }
}
#[test]
fn two_directions_do_not_share_light_or_instant_delivery() {
    let mut l = Line::new(64, 0.25).unwrap();
    for i in 0..34 {
        assert_eq!(l.arriving(), if i == 16 { [1., -1.] } else { [0.; 2] });
        l.send(if i == 0 { [1., -1.] } else { [0.; 2] });
        assert_eq!(l.energy(), if i < 16 { 1. / 32. } else { 0. });
    }
    assert!(Line::<1>::new(64, 0.).is_err());
    assert!(Line::<1>::new(64, 0.3).is_err());
}
