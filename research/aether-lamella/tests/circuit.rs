#![forbid(unsafe_code)]
use aether_lamella::{
    bench::{Past, Trial},
    world::{Setup, World},
    Launch, Pickup, MARK,
};

#[test]
fn common_motion_pays_for_flight_but_writes_nothing() {
    let l = Launch::prepare().unwrap();
    for setup in [Setup::default(), Setup::default().compliant(256.)] {
        let t = Trial {
            setup,
            past: Past::Equal,
            ..Trial::default()
        };
        let z = t
            .compare(l, |a, b| {
                assert_eq!(a.s, b.s);
                assert_eq!(a.s[0], a.s[1]);
                assert_eq!(a.s[1], a.s[2]);
                assert_eq!(a.r.y, 0.);
            })
            .unwrap();
        assert_eq!(z.reaction, 0);
        assert_eq!(z.free.ledger.paid, 0.);
        assert!(z.free.ledger.end.arms > 0.);
        let mut skew = t;
        skew.setup.bridge.length[0] += 1;
        let f = skew.run(l, |_| {}).unwrap();
        assert!(f.ledger.paid > 0. && f.observed.front < f.observed.split);
        assert!(!f.observed.preslip());
    }
}

#[test]
fn exchanging_stations_reverses_the_differential_receiver() {
    let l = Launch::prepare().unwrap();
    let mut t = Trial::default();
    t.setup = t.setup.compliant(256.);
    t.setup.surface.strength = 32.;
    for tap in [Pickup::Face, Pickup::Bond] {
        t.setup.surface.pickup = tap;
        let mut u = t;
        u.setup.reverse = true;
        let [mut a, mut b] = [t, u].map(|p| World::new(p.setup, p.q, p.past.speeds(l)).unwrap());
        for _ in 1..=8192 {
            a.advance().unwrap();
            b.advance().unwrap();
            let [x, y, z] = a.surfaces();
            assert_eq!([y, x, z], b.surfaces());
            assert_eq!(a.receiver().y, -b.receiver().y);
        }
        assert!(a.receiver().y.abs() > 0.);
    }
}

#[test]
fn a_load_cannot_intervene_before_the_return() {
    let l = Launch::prepare().unwrap();
    for length in [1, 4, 8, 17] {
        let mut t = Trial::default();
        t.setup.bridge.length = [length; 3];
        let p = t
            .compare(l, |a, b| {
                if a.tick < 6817 + 8 * length {
                    assert_eq!(a.s, b.s)
                }
                if a.tick < 6817 + 4 * length {
                    assert_eq!(a.r, b.r)
                }
            })
            .unwrap();
        assert_eq!(p.reaction, 6817 + 8 * length);
        assert_eq!(p.free.observed.front, 6817 + 4 * length);
    }
}
#[test]
fn lifetime_without_input_yield_and_all_shoes_compliant() {
    let l = Launch::prepare().unwrap();
    let mut t = Trial::default();
    t.setup = t.setup.compliant(256.);
    t.setup.surface.share = 0.125;
    t.setup.surface.shear = 8.;
    t.setup.surface.bond = 16.;
    t.setup.surface.strength = 32.;
    t.setup.bridge.z = 0.125;
    t.setup.bridge.length = [2; 3];
    let p = t
        .run(l, |x| {
            for station in &x.p.stations[..2] {
                assert_eq!(station.c.slip[1], 0.)
            }
        })
        .unwrap();
    assert!(p.observed.untouched());
    assert_eq!(p.observed.receipt, 6852);
    assert!(p.ledger.energy_error.abs() < 1e-18);
}

#[test]
fn shifted_energy_and_travel_bounds_cover_a_continuation() {
    let l = Launch::prepare().unwrap();
    for mut setup in [Setup::default(), Setup::default().compliant(256.)] {
        setup.bridge.length = [1; 3];
        let mut w = World::new(setup, 4, Past::Mixed.speeds(l)).unwrap();
        for _ in 0..6816 {
            w.advance().unwrap();
        }
        let q = w.bound();
        let start = w.surfaces();
        let r = w.receiver().permanent();
        for _ in 0..8192 {
            w.advance().unwrap();
            for (i, s) in w.surfaces().into_iter().enumerate() {
                assert!((s.y[0] - start[i].y[0]).abs() <= q.hand_travel[i] + 1e-10 * MARK)
            }
            assert!((w.receiver().permanent() - r).abs() <= q.set_travel + 1e-10 * MARK);
        }
    }
}
