#![forbid(unsafe_code)]
#[path = "../controls/keel.rs"]
mod keel;
use aether_bellows::{
    anvil::{Anvil, Circuit},
    optics::opposed,
    press::{point, E},
    trio::{collide, fixture, serial},
    Body,
};
use aether_keel::{
    fixtures::{scale, WEAK},
    relay::Delay,
};
use std::f64::consts::PI;

#[test]
fn symmetric_compression_has_a_closed_solution() {
    let k = 128_f64;
    let x = collide(fixture(), 0., 1. / 8192.).unwrap();
    // s=-d=sin(sqrt(k)t)/sqrt(k), h=0. The load cannot close.
    assert_eq!(x.end.bodies[1], Body::default());
    assert!((x.report.joint_duration - PI / k.sqrt()).abs() < 1e-10);
    assert!((x.report.peak - 1. / k.sqrt()).abs() < 1e-7);
    assert!(x.report.peak < fixture().load.depth);
    assert_eq!(x.end.ledger.work, 0.);
    assert!((x.end.bodies[2].v - 1.).abs() < 1e-12);
    for g in [-1e-6, 1e-6] {
        let near = collide(fixture(), g, 1. / 8192.).unwrap();
        assert_eq!(near.end.ledger.work, 0.);
        assert!(near.end.bodies[1].v.abs() < 2e-5);
    }
}

#[test]
fn putting_one_pair_first_changes_the_answer_without_breaking_the_balance() {
    for loaded in [false, true] {
        let f = serial(true, loaded, 1. / 8192.).unwrap();
        let b = serial(false, loaded, 1. / 8192.).unwrap();
        assert_eq!(f.path, "FBF");
        assert_eq!(b.path, "BFB");
        for r in [&f, &b] {
            assert!(r.de.abs() < 1e-10 && r.dp.abs() < 1e-12);
        }
        assert_eq!(f.work, 0.);
        if loaded {
            assert!((b.work - 0.07036018524).abs() < 1e-9);
        } else {
            for (i, n) in [-13., -10., 33.].into_iter().enumerate() {
                assert!((b.v[i] - n / 27.).abs() < 1e-12);
                assert!((b.v[i] + f.v[2 - i]).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn one_power_interval_can_fit_between_two_zero_samples() {
    let mut a = fixture();
    a.rear = 171.527;
    a.load.drag = 1e6;
    for n in [4096, 8192, 16384] {
        let r = collide(a, 0., 1. / n as f64).unwrap();
        assert!(r.end.ledger.work > 1e-11 && r.end.ledger.max_de < 1e-13);
        assert_eq!(r.report.deliveries, 1);
        assert!((r.report.first_work.unwrap() - 0.14361125).abs() < 1e-6);
    }
}

#[test]
fn the_rear_contact_can_do_work_at_the_front() {
    let mut a = fixture();
    a.rear = 256.;
    let x = collide(a, 0., 1. / 8192.).unwrap();
    assert!(x.report.joint_peak > a.load.depth && x.report.deliveries == 1);
    assert!((x.end.ledger.work - 0.00399027947).abs() < 1e-10);
    let mut free = a;
    free.load.drag = 0.;
    let y = collide(free, 0., 1. / 8192.).unwrap();
    assert!(x.report.peak < y.report.peak);
    assert!(x.end.ledger.max_de < 1e-10);
    assert_ne!(x.end.bodies[2].v, y.end.bodies[2].v);
}

#[test]
fn the_old_fourth_lap_contains_an_isolated_contact() {
    for n in [111, 112] {
        let r = keel::fourth(n).unwrap();
        assert!(r.seat_time < r.contact_time);
        assert_eq!(r.mirror_time < r.contact_time, n == 111);
        assert!(r.ray_energy > 0. && r.start.light[0].p < 0.);
        let a = Anvil::default();
        let e = a.available(r.three);
        assert_eq!(e < a.barrier(), n == 111);
        let v = r
            .three
            .iter()
            .zip(a.mass)
            .map(|(x, m)| x.v * m)
            .sum::<f64>()
            / a.mass.iter().sum::<f64>();
        assert!(r.gap / (r.c - v + (2. * e / a.mass[1]).sqrt()) > 0.5);
        let s = a.press(r.three, 0.5, 1. / 8192., |_| {}).unwrap();
        assert_eq!(s.report.contacts, 1);
        assert_eq!(s.report.first_touch, Some(0.));
        assert!(s.report.joint_duration > 0.17);
        assert_eq!(s.end.ledger.work > 0., n == 112);
        assert_eq!(s.report.first_work.is_some(), n == 112);
        assert!(s.end.ledger.max_de < 1e-12 && s.end.ledger.max_dp < 1e-12);
        let soft = Anvil { rear: 256., ..a }
            .press(r.three, 0.5, 1. / 8192., |_| {})
            .unwrap();
        assert_eq!(soft.end.ledger.work, 0.);
    }
}

#[test]
fn change_the_cut_and_one_contact_can_deliver_twice() {
    for n in [111, 112] {
        let k = keel::fourth(n).unwrap();
        let c = Circuit {
            solid: Anvil::default(),
            end_mass: 1.,
            c: 4.,
            force: 1.,
        };
        let j = c.travel(k.start, true, 4.5, 1. / 8192., |_| {}).unwrap();
        let dark = c.travel(k.start, false, 4.5, 1. / 8192., |_| {}).unwrap();
        assert_eq!(j.report.contacts, 1);
        assert_eq!(j.report.deliveries, if n == 112 { 2 } else { 0 });
        assert_eq!(j.turns.len(), if n == 111 { 2 } else { 1 });
        if n == 111 {
            assert!((j.turns[1].contact.t - 4.47011613).abs() < 1e-7);
        }
        assert_eq!(j.returns.len(), 1);
        assert_eq!(j.releases.len(), 1);
        assert!(j.report.first_release.unwrap() < j.returns[0].contact.t);
        assert!(dark.returns.is_empty());
        assert!((j.end.contact.ledger.work - dark.end.contact.ledger.work).abs() < 1e-12);
        assert!(j.end.contact.ledger.max_de < 5e-11);
        assert!(j.releases[0].contact.t > j.returns[0].contact.t);
    }
}

#[test]
fn a_finite_mirror_from_launch_changes_what_the_same_light_can_do() {
    for f in [1., 2., 4.] {
        let c = Circuit {
            solid: Anvil::default(),
            end_mass: 1.,
            c: 4.,
            force: f,
        };
        let (s, cost) = c.launch(111. / 64., 0.72).unwrap();
        assert!((cost - 0.8496).abs() < 1e-15);
        let x = c.travel(s, true, 10., 1. / 8192., |_| {}).unwrap();
        assert!(x.end.contact.ledger.max_de < 2e-9);
        assert!(x.end.contact.ledger.max_dp < 1e-11);
        assert_eq!(x.report.contacts, if f == 1. { 1 } else { 2 });
        assert_eq!(x.report.deliveries, if f == 2. { 2 } else { 1 });
    }
}

#[test]
fn a_finite_cut_can_hide_a_late_stroke() {
    let c = Circuit {
        solid: Anvil::default(),
        end_mass: 1.,
        c: 4.,
        force: 1.,
    };
    let (s, _) = c.launch(111. / 64., 0.72).unwrap();
    let early = c.travel(s, true, 10., 1. / 8192., |_| {}).unwrap();
    let late = c.travel(s, true, 24., 1. / 8192., |_| {}).unwrap();
    assert_eq!(early.report.deliveries, 1);
    assert!(!c.reach(early.end).unwrap().excluded);
    assert_eq!(late.report.deliveries, 2);
    assert!(c.reach(late.end).unwrap().excluded);
    assert!(late.end.energy > 0. && late.end.contact.ledger.max_dp < 1e-14);
}

#[test]
fn use_the_keel_section_after_both_writes() {
    let r = point();
    for place in [0.5, 1., 1.5] {
        let s = scale("away", "away", place).unwrap();
        let b = s.compare().unwrap().reader;
        assert_eq!(b.v, 0.);
        let old = Delay::centred(2., 0., WEAK).launch(s);
        let pair = opposed(E, 2. * b.x);
        let x = r.expose(pair, r.period(E) / 512., |_| {}).unwrap();
        if place == 1. {
            assert!(matches!(old, Err("coincident reflections")));
            assert_eq!(x.outgoing[0], x.outgoing[1]);
        } else {
            let original = old.unwrap();
            assert_eq!(original.incident, [E, E]);
            let d = original.output[0].energy - original.output[1].energy;
            let now = x.outgoing[0] - x.outgoing[1];
            assert_eq!(d.signum(), now.signum());
            assert!(now.abs() < d.abs());
        }
    }
}

#[test]
fn unfinished_work_is_distinct_from_bad_material() {
    let mut a = Anvil::default();
    let x = keel::fourth(112).unwrap().three;
    let r = a.press(x, 0.04, 1. / 4096., |_| {}).unwrap();
    assert!(r.report.first_release.is_none() && r.report.first_work.is_none());
    assert!(r.end.compression > 0.);
    a.load.drag = -1.;
    assert!(a.press(x, 0.1, 1. / 4096., |_| {}).is_err());
    assert!(collide(fixture(), f64::NAN, 1. / 4096.).is_err());
}
