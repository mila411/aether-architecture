#![forbid(unsafe_code)]
use aether_trestle::{
    bench::{fresh, History, Trial},
    materials::initial,
    Contact, Site,
};

const V: f64 = 5.769742740925417e-4;
#[test]
fn the_launch_inherits_the_same_paid_strike() {
    let (s, press) = fresh(History::Bare).unwrap();
    assert_eq!((s.tick, press), (6654, None));
    assert!((s.speed - V).abs() < 1e-14);
    let t = Trial::closed(initial(), 4, s.speed);
    let mut w = t.world().unwrap();
    assert_eq!(w.totals(), [0.5 * s.speed * s.speed, s.speed]);
    assert!(w.intercept(1.01).is_err() && w.intercept(f64::NAN).is_err());
    w.release().unwrap();
    w.lift().unwrap();
    assert!(w.release().is_err() && w.lift().is_err());
    assert_eq!(w.totals(), [0.5 * s.speed * s.speed, s.speed]);
}
#[test]
fn every_slip_direction_obeys_all_three_momentum_equations() {
    let m = initial().mounts[1];
    let k = Contact::new(m, [8., 8., 4.], 256).unwrap();
    let mut faces = [0; 9];
    for i in -9..=9 {
        for j in -9..=9 {
            for n in -2..=2 {
                let a = [i as f64 * 2e-6, j as f64 * 2e-6, n as f64 * 1e-6];
                let mut s = Site {
                    y: [-5e-7, 4e-7],
                    v: [1e-6; 3],
                    origin: 53.,
                };
                let old = s;
                let flow = k.advance(&mut s, a);
                let mut face = 0;
                for h in 0..3 {
                    let dry = flow.dry_push;
                    let load = flow.spring_push;
                    let ext = [8., 8., 4.][h] * (a[h] - 0.5 * s.v[h]) / 256.;
                    let link = m.pair.link * (s.gap() + old.gap()) / 512.;
                    let impulse = if h == 2 {
                        flow.push()
                    } else {
                        let w = flow.relative[h];
                        let f = m.pair.drag[h] / 256.;
                        face = 3 * face + if w > 0. { 2 } else { usize::from(w == 0.) };
                        assert!(dry[h].abs() <= f);
                        if w != 0. {
                            assert_eq!(dry[h], f.copysign(w))
                        }
                        -dry[h] - load[h] + if h == 0 { -link } else { link }
                    };
                    assert!((m.masses()[h] * (s.v[h] - old.v[h]) - impulse - ext).abs() < 1e-20)
                }
                faces[face] += 1;
                assert!(flow.dry >= 0. && flow.slip >= 0. && flow.numerical >= 0.);
                assert!(flow.error.abs() < 1e-24);
            }
        }
    }
    assert!(faces.iter().all(|n| *n > 0))
}
#[test]
fn a_uniform_flight_is_an_equilibrium_even_across_the_releases() {
    for shared in [false, true] {
        let mut d = initial();
        d.shared = shared;
        let mut t = Trial::closed(d, 4, 0.);
        t.duration = 24;
        t.lift = 732;
        t.launch.drift = 1. / 1024.;
        let u = t.launch.drift;
        let (w, r) = t
            .record(|_, w, s| {
                assert!(w.sites().iter().all(|s| s.v == [u; 3] && s.y == [0.; 2]));
                assert!(s.flow.iter().all(|f| f.loss() == 0.))
            })
            .unwrap();
        assert_eq!(r.initial, [w.mass() * u * u * 0.5, w.mass() * u]);
        assert_eq!(r.final_totals, r.initial)
    }
}
#[test]
fn cutting_both_routes_does_not_discard_the_wave() {
    let mut d = initial();
    d.shared = false;
    let mut t = Trial::closed(d, 4, V);
    t.duration = 25;
    let mut returns = 0;
    let (w, r) = t
        .record(|i, w, s| {
            assert_eq!(w.sites()[2], Site::default());
            if i >= t.release {
                assert_eq!(s.incoming[2], [0.; 3])
            }
            if s.incoming[1][1] != 0. && returns == 0 {
                returns = i
            }
        })
        .unwrap();
    let hop = d.direct.unwrap().cells(t.rate());
    assert_eq!(r.dates[1], r.dates[0] + hop);
    assert_eq!(returns, r.dates[0] + 2 * hop);
    assert!(!w.attached() && w.fed());
    assert!(r.bills[3] == 0. && r.balance()[0].abs() < 1e-19 && r.balance()[1].abs() < 1e-16)
}
#[test]
fn reject_bad_scales_or_unresolved_rates() {
    for f in [0., -1., f64::NAN, 1e-14, f64::INFINITY] {
        let mut d = initial();
        d.mounts[1].foot = f;
        assert!(Trial::closed(d, 4, V).world().is_err());
    }
    assert!(Trial::closed(initial(), 0, V).world().is_err());
    assert!(Trial::closed(initial(), 4, f64::NAN).world().is_err());
}
