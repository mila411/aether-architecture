#![forbid(unsafe_code)]
use aether_harp::Sum;
use aether_witness::{
    bench::{nominal, History, Road, HISTORIES},
    Carriage, Catch, Flyback, LampEnd, Load, Motion, Pointer, Rub, Shape,
};

#[test]
fn a_missing_spring_can_move_an_observer_and_leave_it_without_the_record() {
    let n = 64;
    let mut roads = [History::Once, History::Late].map(|past| Road::new(nominal(n), past).unwrap());
    let start = roads[0].lab.world().lamp();
    let mut ports = [LampEnd::new(start, Flyback::new(1., false).unwrap()); 2];
    let mut reference = [LampEnd::new(start, Pointer::new(Shape::calibrated()).unwrap()); 2];
    let mut spent = [Sum::default(); 2];
    let mut hits = [Vec::new(), Vec::new()];
    let mut witness = None;
    for k in 1..=48 * n {
        let planes = roads.each_mut().map(|w| w.step().unwrap());
        if k < 1458 {
            assert_eq!(planes[0].received, planes[1].received)
        }
        for i in 0..2 {
            let tr = ports[i].step(&planes[i], n).unwrap();
            let a = reference[i].step(&planes[i], n).unwrap();
            if k <= 1536 {
                assert_eq!(ports[i].wheels.reference, reference[i].wheels.reference);
                assert_eq!(ports[i].wheels.moving, reference[i].wheels.moving);
                assert_eq!(ports[i].load.motion(), reference[i].load.motion)
            }
            if let Some(u) = tr.impact {
                let v = a.impact.unwrap();
                assert_eq!((u.at, u.heat), (v.at, v.heat));
                hits[i].push((k, u.at))
            }
            spent[i].add(tr.heat);
            let lab = &mut roads[i].lab;
            if k % n == 0 || k == 1956 {
                let inventory = lab.audit();
                let real = inventory.energy() - inventory.source.energy()
                    + ports[i].energy()
                    + spent[i].get();
                assert!((real - nominal(n).price()).abs() < 1e-12)
            }
        }
        if k == 1536 {
            assert_ne!(ports[0].load.motion(), ports[1].load.motion())
        }
        if k == 1955 {
            assert!(!ports[0].load.at_rest())
        }
        if (1956..=1973).contains(&k) {
            for (p, e) in ports.iter().zip(&planes) {
                assert!(p.load.at_rest() && !p.load.open());
                assert_eq!(p.load.guide(), "drive");
                assert_eq!(
                    [p.wheels.reference, p.wheels.moving, p.load.energy()].map(f64::to_bits),
                    [0; 3]
                );
                assert_eq!(e.absorbed_power(n), 0.)
            }
            assert_ne!(spent[0].get(), spent[1].get());
            assert_ne!(ports[0].wheels.axial, ports[1].wheels.axial);
            witness = Some(ports);
        }
        if k == 1974 {
            assert_ne!(ports[0].wheels.reference, ports[1].wheels.reference);
            let mut pair = witness.unwrap();
            let dp = pair[0].wheels.axial - pair[1].wheels.axial;
            let mut equal_p = pair[1];
            equal_p.wheels.axial = pair[0].wheels.axial;
            let e = planes[0].absorbed_power(n) / n as f64;
            for p in &mut pair {
                p.step(&planes[0], n).unwrap();
            }
            equal_p.step(&planes[0], n).unwrap();
            let [a, b] = pair.map(|p| p.wheels.reference);
            assert!(a > b && ((a - b) * (a + b) + e * dp / 64.).abs() < 1e-21);
            assert_eq!(equal_p.wheels.reference, a)
        }
        if k >= 1974 {
            assert!(ports.iter().all(|m| m.load.at_rest()))
        }
    }
    assert_eq!(hits, [vec![(1797, Catch::Lip)], vec![(1665, Catch::Roof)]]);
    assert_eq!(roads.each_ref().map(|x| x.first), [Some(600), Some(1049)]);
    assert_eq!(roads.each_ref().map(|x| x.change), [Some(686), Some(728)]);
}

#[test]
fn a_paid_but_blind_hand_is_different_from_a_disconnected_hand() {
    let n = 64;
    let mut roads = [History::Once, History::Late].map(|h| Road::new(nominal(n), h).unwrap());
    let mut m = [LampEnd::new(roads[0].lab.world().lamp(), Rub::new(0.01).unwrap()); 2];
    let mut moved = false;
    for _ in 0..48 * n {
        for (lamp, w) in m.iter_mut().zip(&mut roads) {
            lamp.step(&w.step().unwrap(), n).unwrap();
            moved |= lamp.load.hands[0].motion != Motion::default()
        }
        assert_eq!(m[0].load.hands, m[1].load.hands)
    }
    assert!(moved);
    assert_ne!(m[0].wheels.reference, m[1].wheels.reference)
}

#[test]
fn parking_the_roof_preserves_every_throw_and_loses_one_answer() {
    for (i, past) in HISTORIES.into_iter().enumerate() {
        let mut w = Road::new(nominal(96), past).unwrap();
        let mut pair = [false, true]
            .map(|l| LampEnd::new(w.lab.world().lamp(), Carriage::calibrated(l, false)));
        let mut seen = false;
        for _ in 0..48 * 96 {
            let light = w.step().unwrap();
            let [a, b] = pair.each_mut().map(|p| p.step(&light, 96).unwrap());
            assert_eq!(a.throw, b.throw);
            seen |= a.throw.is_some();
            assert_eq!(pair[0].load.slide, pair[1].load.slide)
        }
        assert!(seen);
        let stop = pair.map(|p| p.load.pointer.landing().unwrap());
        assert_eq!(stop[1], if i < 2 { Catch::Lip } else { Catch::Roof });
        assert_eq!(stop[0] != stop[1], past == History::Late);
    }
}
