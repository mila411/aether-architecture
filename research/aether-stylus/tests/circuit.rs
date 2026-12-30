#![forbid(unsafe_code)]
use aether_stylus::{
    bench::{Material, MARK},
    circuit::{Circuit, Log, Road},
    Tap,
};
use aether_trestle::bench::preset;
const V: f64 = 5.769742740925417e-4;
#[test]
fn the_mass_of_a_locked_reader_is_the_old_foot() {
    for road in [Road::Round, Road::Level] {
        let tap = Material::new(0.015625, 0.25, 1000., 0., 0.5).reader(Tap::Hand, 0.);
        let mut net = Circuit::new(road, tap, 4, V, false).unwrap();
        let mut trace = Log::begin(&net);
        let mut peak = 0_f64;
        let mut t = preset(road.name(), 4, V).unwrap();
        t.duration = 40;
        t.record(|i, old, f| {
            let r = net.step().unwrap();
            trace.tick(i, &net, &r);
            let z = net.receiver();
            assert_eq!(z.y[2], 0.);
            for (v, w) in [z.y[0], z.y[1], z.v[3], r.incident, r.answer]
                .into_iter()
                .zip([
                    old.sites()[2].y[0],
                    old.sites()[2].y[1],
                    old.sites()[2].v[2],
                    f.incoming[2][2],
                    f.incoming[1][2],
                ])
            {
                peak = peak.max((v - w).abs())
            }
        })
        .unwrap();
        trace.finish(&net).unwrap();
        assert!(peak < 1e-16, "{peak:e}");
        assert_eq!(trace.first, 2721);
        assert_eq!(trace.c.g.first, if road == Road::Round { 6893 } else { 0 });
    }
}
#[test]
fn a_centred_load_preserves_zero_separation_even_when_the_reader_moves() {
    let tap = Material::new(0.0078125, 0.125, 0.125, 4., 0.25).reader(Tap::Centre, 0.);
    let mut n = Circuit::new(Road::Level, tap, 4, V, false).unwrap();
    let mut p = n.clone();
    let mut log = Log::begin(&n);
    let mut fee = Log::begin(&p);
    for i in 1..=16384 {
        let a = n.step().unwrap();
        log.tick(i, &n, &a);
        let b = p.with_return(if i <= 4096 { 0. } else { 1. }).unwrap();
        fee.tick(i, &p, &b);
        assert_eq!(n.receiver().gap(), 0.);
        if i < 4769 {
            assert_eq!(n.old(), p.old())
        }
        if i < 6817 {
            assert_eq!(n.receiver(), p.receiver())
        }
    }
    log.finish(&n).unwrap();
    fee.finish(&p).unwrap();
    assert!(log.c.d.peak() > 0.01 * MARK && log.c.first > 0);
    assert!(fee.cost[3] > 0. && log.errors[0].abs() < 1e-18 && fee.errors[1].abs() < 1e-17);
}
#[test]
fn a_separate_foot_stays_empty_with_all_four_bodies_present() {
    let g = Material::new(0.0078125, 0.125, 0.125, 4., 0.25).reader(Tap::Hand, 0.);
    let mut n = Circuit::new(Road::Level, g, 4, V, true).unwrap();
    let mut log = Log::begin(&n);
    for i in 1..=16384 {
        let r = n.step().unwrap();
        log.tick(i, &n, &r);
        assert_eq!(n.receiver(), Default::default())
    }
    log.finish(&n).unwrap();
    assert_eq!((log.first, log.c.push), (0, 0.));
    assert!(log.errors[0].abs() < 1e-18)
}

#[test]
fn exchanging_responses_takes_two_flights_and_preserves_the_pair() {
    use aether_stylus::circuit::grid;
    let m = grid(3327).unwrap();
    assert_eq!(m, Material::new(6. / 256., 0.5, 1.5, 32., 0.25));
    let mut w = [m, m.free()]
        .map(|v| Circuit::new(Road::Level, v.reader(Tap::Centre, 0.), 4, V, false).unwrap());
    let mut old = w.clone();
    let mut l = w.each_ref().map(Log::begin);
    let mut departure = 0;
    let mut difference = 0;
    for i in 1..=16384 {
        let r = Circuit::cross(&mut w).unwrap();
        for k in 0..2 {
            let s = old[k].step().unwrap();
            l[k].tick(i, &w[k], &r[k]);
            assert_eq!(w[k].receiver().gap(), 0.);
            if i < 6817 {
                assert_eq!(s.incident, r[k].incident)
            }
        }
        if departure == 0 && r[0].c.sent[1] != r[1].c.sent[1] {
            departure = i
        }
        if difference == 0 && w[0].receiver() != old[0].receiver() {
            difference = i
        }
    }
    assert!(departure > 2721 && difference >= departure + 4096);
    for (a, b) in l.iter_mut().zip(&w) {
        a.finish(b).unwrap()
    }
    assert_eq!(l[0].cost[3], -l[1].cost[3]);
    assert_eq!(l[0].cost[4], -l[1].cost[4]);
    assert_ne!(l[0].cost[3], 0.);
}

#[test]
fn two_identical_displays_can_cover_different_spring_histories() {
    use aether_stylus::optical::Trial;
    let trial = Trial {
        road: Road::Level,
        row: 3327,
        q: 4,
        speed: V,
        duration: 192,
    };
    let a = trial.run("normal", |_, _, _| {}).unwrap();
    let b = trial.run("cut", |_, _, _| {}).unwrap();
    assert_eq!(a.before.end, b.before.end);
    assert_eq!(a.ledger.c.x.again, 6877);
    assert_eq!(b.ledger.c.x.again, 0);
    for x in [&a, &b] {
        assert_eq!((x.gap_speed, x.first_gap), (0., 0));
        assert!(x.bound.unwrap().slack > 0.);
        assert!(x.ledger.errors[0].abs() < 1e-17);
    }
    let longer = Trial {
        duration: 256,
        ..trial
    }
    .run("normal", |_, _, _| {})
    .unwrap();
    assert_eq!(longer.ledger.c.end.y, a.ledger.c.end.y);
}
