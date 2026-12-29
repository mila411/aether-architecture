#![forbid(unsafe_code)]
use aether_harp::Sum;
use aether_reprise::{Apparatus, Event, Material, Port};
use aether_witness::{
    bench::{nominal, History, Road, HISTORIES},
    Flyback, LampEnd,
};

fn worlds(past: History, m: Material, p: Port) -> (Road, Apparatus) {
    let r = Road::new(nominal(64), past).unwrap();
    let a = Apparatus::new(r.lab.world().lamp(), m, p).unwrap();
    (r, a)
}
fn launch(past: History, m: Material, p: Port, k: usize) -> Apparatus {
    let (mut road, mut a) = worlds(past, m, p);
    for _ in 1..=k {
        a.absorb(&road.step().unwrap(), 64).unwrap();
        a.advance(1. / 64., false, |_, _| {}).unwrap();
    }
    a
}

#[test]
fn every_history_has_one_launch_and_two_positive_transfers() {
    for (i, past) in HISTORIES.into_iter().enumerate() {
        let (mut r, mut a) = worlds(past, Material::default(), Port::Coupled);
        let start = a.energy();
        let (mut received, mut heat) = (Sum::default(), Sum::default());
        let mut incoming = Vec::new();
        let mut returns = Vec::new();
        for k in 1..=3072 {
            let p = r.step().unwrap();
            let e = p.received.iter().copied().collect::<Sum>().get();
            if (1496..1974).contains(&k) {
                assert_eq!(e, 0.)
            }
            received.add(e);
            a.absorb(&p, 64).unwrap();
            let cost = a
                .advance(1. / 64., false, |_, e| match e {
                    Event::Strike { speed, received } => incoming.push((k, speed, received)),
                    Event::Return { speed, delivered } => returns.push((k, speed, delivered)),
                    Event::Miss { .. } => panic!("missed seat"),
                    _ => (),
                })
                .unwrap();
            heat.add(cost.total());
            assert!((a.energy() + heat.get() - start - received.get()).abs() < 1e-13);
            if (1956..=1962).contains(&k) {
                assert!(a.quiet());
                assert_eq!(a.guide(), "drive");
                assert!(a.local().iter().all(|x| x.to_bits() == 0));
                assert!(a.recipient_energy() > 0.);
            }
            if (1967..=1973).contains(&k) {
                let p = a.pointer();
                assert!(if i < 2 { p.x >= 1e-5 } else { p.x <= -1e-5 });
                assert_eq!(a.recipient_energy(), 0.);
            }
        }
        r.lab.audit();
        assert_eq!(r.first, [Some(600), Some(600), Some(1049), None][i]);
        assert_eq!(r.change, [None, Some(686), Some(728), None][i]);
        assert_eq!((incoming.len(), returns.len()), (1, 1));
        assert_eq!(incoming[0].0, [1797, 1797, 1665, 1664][i]);
        assert_eq!(returns[0].0, [1964, 1964, 1965, 1963][i]);
        assert!(incoming[0].2 > 0. && returns[0].2 > 0.);
        assert!((incoming[0].2 / returns[0].2 - 1.).abs() < 1e-12);
        assert!(incoming[0].1 * returns[0].1 < 0.);
    }
}

#[test]
fn a_fixed_absorber_reproduces_the_old_trajectory() {
    for past in [History::Once, History::Late] {
        let (mut r, mut a) = worlds(past, Material::default(), Port::Absorber);
        let mut old = LampEnd::new(r.lab.world().lamp(), Flyback::new(1., false).unwrap());
        let mut ledger = 0.;
        for _ in 1..=3072 {
            let light = r.step().unwrap();
            a.absorb(&light, 64).unwrap();
            let z = old.step(&light, 64).unwrap();
            let heat = a
                .advance(1. / 64., false, |_, e| {
                    assert!(!matches!(e, Event::Return { .. }))
                })
                .unwrap();
            ledger += heat.total() - z.heat;
            // Reprise also uses this guide on a strike from the seat.
            let track = match old.load.guide() {
                "return" => "guide",
                s => s,
            };
            assert_eq!(a.guide(), track);
            let [left, right] = old.load.pads.hands.map(|h| h.motion);
            assert_eq!(&a.local()[4..], &[left.x, left.v, right.x, right.v]);
            assert!((a.pointer().x - old.load.motion().x).abs() < 1e-12);
            assert!((a.pointer().v - old.load.motion().v).abs() < 1e-12);
            assert_eq!(a.recipient_energy(), 0.);
            assert_eq!(&a.local()[0..2], &[old.wheels.reference, old.wheels.moving]);
            assert!((a.energy() + ledger - old.energy()).abs() < 1e-13);
        }
    }
}

#[test]
fn only_the_recipient_carries_the_new_stroke_through_darkness() {
    let mut a = launch(History::Once, Material::default(), Port::Coupled, 1956);
    let mut b = launch(History::Late, Material::default(), Port::Coupled, 1956);
    assert!(a.quiet() && b.quiet());
    assert_ne!(a.axial(), b.axial());
    let before = (a, b);
    a.swap_recipients(&mut b).unwrap();
    let mut mirror = a;
    mirror.reflect_recipient();
    assert_eq!(a.energy(), mirror.energy());
    let mut open = b;
    open.uncouple_seat();
    let mut group = [a, b, before.0, before.1, mirror, open];
    for _ in 1957..=1973 {
        for z in &mut group {
            z.advance(1. / 64., false, |_, _| {}).unwrap();
        }
        assert_eq!(group[0].local(), group[3].local());
        assert_eq!(group[1].local(), group[2].local());
        assert_eq!(group[0].pointer().x, -group[4].pointer().x);
        assert!(group[5].quiet())
    }
    assert!(group[0].pointer().x < -1e-5 && group[1].pointer().x > 1e-5);
    assert!(group[5].recipient_energy() > 0.);
}

#[test]
fn dry_rest_is_stable_for_both_signs_without_a_latch() {
    let m = Material {
        friction: 0.02,
        ..Material::default()
    };
    for past in [History::Once, History::Late] {
        let mut a = launch(past, m, Port::Coupled, 1956);
        let y = a.recipient();
        assert!(a.held() && a.quiet() && m.slope(y.x).abs() < m.friction);
        assert_eq!(y.v, 0.);
        assert_eq!(y.x < 0., past == History::Once);
        assert!(a.recipient_energy() > 0.);
        for _ in 0..1024 {
            a.advance(0.125, false, |_, _| panic!()).unwrap();
            assert_eq!(a.recipient(), y)
        }
    }
}

#[test]
fn a_missed_pass_reverses_the_first_reading() {
    for (mass, cubic, expected) in [(1., 3200., "+"), (1., 4000., "x-"), (2., 3200., "x-+-")] {
        let mut a = launch(
            History::Once,
            Material {
                mass,
                cubic,
                ..Material::default()
            },
            Port::Coupled,
            1800,
        );
        let mut seq = String::new();
        for _ in 1801..=3072 {
            a.advance(1. / 64., false, |_, e| match e {
                Event::Miss { .. } => seq.push('x'),
                Event::Return { speed, .. } => seq.push(if speed > 0. { '+' } else { '-' }),
                _ => (),
            })
            .unwrap();
        }
        assert_eq!(seq, expected)
    }
}

#[test]
fn a_static_residue_can_change_sign_without_changing_the_recall() {
    for past in [History::Once, History::Late] {
        for mass in [0.999, 1.001] {
            let m = Material {
                mass,
                friction: 5e-6,
                ..Material::default()
            };
            let mut a = launch(past, m, Port::Coupled, 1957);
            assert!(a.quiet());
            for k in 1958..=3072 {
                a.advance(1. / 64., false, |_, _| {}).unwrap();
                if k == 1967 {
                    assert_eq!(a.pointer().x > 0., past == History::Once);
                    assert!(a.pointer().x.abs() >= 1e-5)
                }
            }
            assert!(a.held() && a.quiet());
            assert_eq!(a.recipient().x > 0., (past == History::Once) == (mass > 1.));
            assert!(a.recipient().x.abs() < 1e-5)
        }
    }
}
