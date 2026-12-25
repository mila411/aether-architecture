#![forbid(unsafe_code)]
use aether_undertow::{Channel, Current, Launch, Launch::*, Mouth, Profile};

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 3e-12, "{x} {y}")
}
fn port(work: f64) -> Mouth {
    Mouth {
        x: 2.,
        tick: None,
        work,
    }
}
#[test]
fn only_the_return_opens_the_contact() {
    let m = port(1. / 6.);
    let p = P.profile();
    let q = Q.profile();
    let r = m.run(&p).unwrap();
    assert_eq!(r.transfers.len(), 1);
    assert_eq!(r.wire(0.025).unwrap(), "W");
    let w = r.transfers[0].window;
    assert!(w.from > p.half());
    close(w.from, 17. / 3.);
    close(w.to, 6.);
    close(r.load, 19. / 648.);
    close(r.energy(), p.energy());
    let other = m.run(&q).unwrap();
    assert_eq!(other.load, 0.);
    assert!(other.transfers.is_empty());
    let (total, pure) = Current::pulse(&p, m.x, w.from, w.to, 64).unwrap();
    close(r.load, total);
    close(pure, 0.01368947498148);
    assert!(pure > 1. / 128. && pure < 1. / 64.);
    for i in 0..=50 {
        let t = (17. + i as f64 / 50.) / 3.;
        let a = Current::at(&p, 2., t);
        close(
            a.amplitude,
            2. * (29. - 3. * t * t + t.powi(3) / 3.) / (t * t),
        );
        assert!(a.coherent() <= a.power)
    }
}

#[test]
fn wide_and_narrow_openings_have_different_counts() {
    for (g, count) in [
        (0.17, 0),
        (0.169, 1),
        (1. / 12., 1),
        (1. / 16., 2),
        (0.02, 6),
    ] {
        assert_eq!(port(g).openings(&P.profile()).unwrap().len(), count);
    }
    let g = 6. - 34f64.sqrt();
    for diff in [1e-6, 1e-9, 1e-12] {
        assert!(port(g + diff).openings(&P.profile()).unwrap().is_empty());
        let w = port(g - diff).openings(&P.profile()).unwrap();
        assert_eq!(w.len(), 1);
        assert!(w[0].from < 34f64.sqrt() && w[0].to > 34f64.sqrt());
    }
}

#[test]
fn paid_tick_changes_the_second_job_without_changing_the_gate() {
    let m = port(1. / 16.);
    let p = P.profile();
    let r = m.run(&p).unwrap();
    let a = Mouth {
        tick: Some(0.4),
        ..m
    }
    .run(&p)
    .unwrap();
    assert_eq!(r.wire(1. / 32.).unwrap(), "WW");
    assert_eq!(a.wire(1. / 32.).unwrap(), "TW");
    for (one, two) in r.transfers.iter().zip(&a.transfers[1..]) {
        assert_eq!(one.window.from, two.window.from);
        assert_eq!(one.window.to, two.window.to);
        close(one.back, two.back);
    }
    close(r.transfers[0].into, a.transfers[1].into);
    assert!(r.transfers[1].back > 0.022);
    assert!(r.transfers[1].net() > 0.04);
    assert!(a.transfers[2].net() < 0.027);
    assert_eq!(a.wire(1. / 64.).unwrap(), "TWW");
}

#[test]
fn press_pair_supplies_a_one_tick_dilemma() {
    let m = Mouth {
        x: 4.5,
        tick: Some(0.4),
        work: 0.18,
    };
    let a = m.run(&A.profile()).unwrap();
    let b = m.run(&B.profile()).unwrap();
    assert_eq!(a.wire(1. / 16.).unwrap(), "T");
    assert_eq!(b.wire(1. / 16.).unwrap(), "TW");
    close(
        b.load,
        Mouth { tick: None, ..m }.run(&B.profile()).unwrap().load,
    );
    assert!(b.transfers[1].window.from > 5.);
    assert_ne!(a.clock, b.clock);
}

#[test]
fn audit_three_balances_after_multiple_circuits() {
    for l in Launch::ALL {
        let p = l.profile();
        for x in 0..=8 {
            for g in [0.04, 0.13, 0.18, 0.27] {
                let m = Mouth {
                    x: x as f64 * 0.375,
                    tick: Some(0.12),
                    work: g,
                };
                let r = m.run(&p).unwrap();
                close(p.energy(), r.energy());
                let (mut w, mut t) = (0., 0.);
                for e in r.transfers {
                    match e.window.channel {
                        Channel::Clock => t += e.net(),
                        Channel::Load => w += e.net(),
                        _ => unreachable!(),
                    }
                    assert!(w >= -1e-13 && t >= -1e-13 && w + t <= p.energy() + 1e-12);
                }
                close(r.load, w);
                close(r.clock, t);
            }
        }
    }
}

#[test]
fn reversing_the_cut_and_direction_preserves_the_payments() {
    let p = A.profile();
    let q = Profile::new((0..10).map(|j| p.at(3. - j as f64)).collect()).unwrap();
    let m = Mouth {
        x: 4.5,
        tick: Some(0.1),
        work: 0.125,
    };
    let a = m.run(&p).unwrap();
    let b = Mouth { x: 3. - m.x, ..m }.run(&q).unwrap();
    assert_eq!(a.transfers.len(), b.transfers.len());
    close(a.load, b.load);
    close(a.clock, b.clock);
    for (e, f) in a.transfers.iter().zip(&b.transfers) {
        close(e.into, f.into);
        close(e.back, f.back);
    }
}

#[test]
fn exchange_preserves_polarization_energy_and_inverts() {
    for c in [Channel::Clock, Channel::Load] {
        for x in [Channel::Clear, Channel::Clock, Channel::Load] {
            assert_eq!(x.exchange(c).exchange(c), x)
        }
    }
}

#[test]
fn no_silent_truncation() {
    let p = P.profile();
    for v in [0., -0.1, f64::NAN, f64::INFINITY, 1e-7] {
        assert!(port(v).run(&p).is_err())
    }
    assert!(port(0.2).run(&Profile::new(vec![1., 2.]).unwrap()).is_err());
    assert!(port(0.2).run(&p).unwrap().wire(0.).is_err());
    assert!(Current::pulse(&p, 2., 1., 11., 32).is_err());
}
