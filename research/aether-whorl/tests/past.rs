#![forbid(unsafe_code)]
use aether_whorl::{
    late::{match_age, OldLight, Receipt, SHORTENED},
    release::{Query, Silence},
    trial::Trial,
};

#[test]
fn one_timestamped_completion_without_a_question() {
    let o = OldLight::Shortened;
    let r = o.alone(1024).unwrap();
    let s = Silence::after(r.end).unwrap();
    let x = Receipt::only(r, SHORTENED).unwrap();
    assert!((20000. ..50000.).contains(&x.age) && x.site == "sum");
    assert!(s.at(20000. - SHORTENED).unwrap().0 < 1.);
    assert!(s.at(50000. - SHORTENED).unwrap().0 > 1.);
    let (e, y, z) = match_age(o, Query::Reversed, 1. / 256., 1. / 64., 1024).unwrap();
    assert!((0.009..0.01).contains(&e));
    assert_eq!(y.site, z.site);
    assert!((x.age - z.age).abs() < 1e-4);
    assert!(match_age(o, Query::Level, 1. / 256., 1. / 64., 256).is_err());
}

#[test]
fn tilting_old_light_keeps_every_input_power_and_can_make_a_false_receipt() {
    let launch = Trial::FORWARD.run(512).unwrap().prepared.ledger().incident;
    for (at, site) in [(2, Some("sum")), (4, None), (7, Some("difference"))] {
        let o = OldLight::Tilt { at, radians: 0.001 };
        let r = o.alone(512).unwrap();
        assert!((launch - r.end.ledger().incident).abs() < 1e-11);
        assert_eq!(
            Silence::after(r.end).unwrap().sole().unwrap().map(|x| x.0),
            site
        )
    }
    assert!(OldLight::Tilt {
        at: 8,
        radians: 0.001
    }
    .alone(512)
    .is_err());
}

#[test]
fn the_turn_time_is_bracketed_before_the_numerical_fit() {
    use aether_whorl::enclose::{certify, SCALE};
    let x = certify().unwrap().dated().unwrap();
    assert!(x.old_ceiling_at_20000.hi < SCALE);
    assert!(x.fast_floor_at_20000.lo > SCALE);
    assert!(x.slow_ceiling_at_50000.hi < SCALE);
    assert!(x.old_floor_at_50000.lo > SCALE)
}
