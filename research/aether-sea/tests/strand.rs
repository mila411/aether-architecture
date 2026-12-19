//! Live pair dynamics. These tests do not use any archived table.
use aether_sea::{
    strand::{Cadence, Meeting, Order, Run, Strand},
    Axes, Law, Shear, Turn,
};
use std::f64::consts::TAU;

fn loop_at(seed: Option<u64>, dt: f64) -> Strand {
    let k = Law::default().conservative().with_shear(Shear {
        rigidity: 1.,
        density: 0.25,
        tau: 2.,
        axes: Axes::All,
        thinning: None,
    });
    let mut ring = Strand::new(
        k,
        3.,
        &[1., 0.8, 1.2, 0.9, 1.1, 1., 0.9, 1.1],
        Cadence { max: dt, seed },
        |x| (0.4 + 0.06 * (TAU * x / 8.).sin(), Turn::default()),
    )
    .unwrap();
    ring.excite(|x| (0.02 * (x * TAU / 8.).cos(), 0.)).unwrap();
    ring
}

#[test]
fn disjoint_encounters_commute_and_illegal_updates_are_atomic() {
    let mut a = loop_at(Some(211), 1. / 32.);
    let keys = (0..8).filter(|&i| a.ready(i)).collect::<Vec<_>>();
    assert!(keys.len() >= 2);
    let (x, y) = (keys[0], keys[1]);
    let mut b = a.clone();
    for i in [(x + 1) % 8, (x + 7) % 8, 8, usize::MAX] {
        assert!(a.meet(i).is_err());
        assert_eq!(a, b);
    }
    let xy = (a.meet(x).unwrap(), a.meet(y).unwrap());
    let yx = (b.meet(y).unwrap(), b.meet(x).unwrap());
    assert_eq!(xy, (yx.1, yx.0));
    assert_eq!(a, b);
    assert!(a.excite(|_| (1., 0.)).is_err());
    assert!(a.audit(1., 1_000, Order::Back).is_err());
    assert_eq!(a, b);
}

#[test]
fn a_local_wave_recoils_only_at_an_adjacent_pair() {
    let mut ring = Strand::new(
        Law::default(),
        1.5,
        &[1.; 6],
        Cadence {
            max: 0.05,
            seed: None,
        },
        |_| (0., Turn::default()),
    )
    .unwrap();
    ring.excite(|x| if x == 0. { (0.1, 0.) } else { (0., 0.) })
        .unwrap();
    let before = ring.clone();
    let e = ring.meet(0).unwrap();
    assert_eq!(e.elapsed, [0.025; 2]);
    assert!(ring.particle(0).unwrap().1 < 0. && ring.particle(1).unwrap().1 > 0.);
    assert!(ring.particle(1).unwrap().2.p[3] > 0.);
    for i in 2..6 {
        assert_eq!(ring.particle(i), before.particle(i));
    }
    assert_eq!(ring.momentum(), before.momentum());
    assert!(!ring.ready(5));
}

#[test]
fn a_cut_costs_no_global_barrier_and_alignment_matters() {
    let t = loop_at(Some(211), 1. / 32.);
    let frozen = t.clone();
    let a = t.audit(1., 10_000, Order::Front).unwrap();
    let b = t.audit(1., 10_000, Order::Back).unwrap();
    assert_eq!(t, frozen);
    assert!(a.age_spread > 0. && b.age_spread > 0.);
    assert_ne!(a.events, b.events);
    assert_eq!(a.end, b.end);
    assert!((a.heat - b.heat).abs() < 1e-14 && b.heat > 0.);
    assert!(a.momentum_change.abs() < 1e-12 && a.residual().abs() < 5e-4);
    assert!((a.mixed_residual - b.mixed_residual).abs() > 1e-7);
    let coarse = loop_at(None, 1. / 32.)
        .audit(1., 2000, Order::Front)
        .unwrap();
    let fine = loop_at(None, 1. / 64.)
        .audit(1., 2000, Order::Front)
        .unwrap();
    assert!(fine.residual().abs() < 0.35 * coarse.residual().abs());
}

#[test]
fn a_clock_sum_is_only_an_audit_of_each_meeting() {
    for order in [Order::Front, Order::Back, Order::Any(101)] {
        let mut run = Run::new(loop_at(Some(37), 1. / 32.), order);
        let p = run.ring().momentum();
        let mut age = [0.; 8];
        let mut counts = [0; 8];
        let mut last = 0.;
        let mut descents = 0;
        for _ in 0..900 {
            let e = run.advance().unwrap();
            let (i, j) = (e.edge, (e.edge + 1) % 8);
            age[i] += e.elapsed[0];
            age[j] += e.elapsed[1];
            counts[i] += 1;
            assert!((age[i] - age[j]).abs() < 1e-12);
            assert!(e.heat >= 0.);
            descents += usize::from(age[i] < last);
            last = age[i];
        }
        assert!(descents > 0 && counts.iter().all(|&n| n > 65));
        assert!((run.ring().momentum() - p).abs() < 1e-12);
    }
}

#[test]
fn a_private_owner_per_particle_sends_exactly_the_local_stream() {
    let ring = loop_at(Some(73), 1. / 32.);
    let mut work = Run::new(ring.clone(), Order::Any(211));
    let point = 0.31;
    let mut stream = Vec::<Meeting>::new();
    for _ in 0..1000 {
        let e = work.advance().unwrap();
        if (point - e.left).rem_euclid(ring.circumference()) < e.length {
            stream.push(e);
        }
        if stream.len() == 84 {
            break;
        }
    }
    assert_eq!(stream.len(), 84);
    assert!(stream.iter().any(|e| e.edge != stream[0].edge));
    for reverse in [false, true] {
        let mut observed = Vec::new();
        ring.clone()
            .listen(point, reverse, 2_000, |e| {
                observed.push(e);
                Ok(observed.len() == stream.len())
            })
            .unwrap();
        assert_eq!(stream, observed);
    }
    assert!(ring.clone().listen(point, false, 2, |_| Ok(false)).is_err());
    assert_eq!(
        ring.listen(point, false, 100, |_| Err("broken aperture")),
        Err("broken aperture")
    );
}

#[test]
fn invalid_material_and_unresolved_motion_fail_before_commit() {
    let start = |lengths: &[f64], dt| {
        Strand::new(
            Law::default(),
            2.,
            lengths,
            Cadence {
                max: dt,
                seed: None,
            },
            |x| (-40. * x, Turn::default()),
        )
    };
    for lengths in [&[1., 1.][..], &[1., 0., 1.], &[f64::NAN, 1., 1.]] {
        assert!(start(lengths, 0.001).is_err());
    }
    for dt in [0., 1., f64::INFINITY, f64::NAN] {
        assert!(start(&[1.; 4], dt).is_err());
    }
    let mut s = start(&[1.; 4], 0.05).unwrap();
    let copy = s.clone();
    assert!(s
        .excite(|x| if x > 1. { (f64::NAN, 0.) } else { (0., 1.) })
        .is_err());
    assert_eq!(s, copy);
    assert!(s.meet(0).is_err());
    assert_eq!(s, copy);
    assert!(s.audit(10., 1, Order::Front).is_err());
}

#[test]
fn a_ring_can_wait_forever_without_a_single_missing_neighbour() {
    let mut equal = loop_at(None, 1. / 32.);
    let rates = [[0.99, 1.01]; 8];
    equal.set_clock_rates(&rates).unwrap();
    assert!((0..8).all(|i| equal.next_edge(i) == Some(i) && !equal.ready(i)));
    let mut run = Run::new(equal.clone(), Order::Any(73));
    assert!(run.blocked() && run.advance().is_err());
    assert_eq!(*run.ring(), equal);

    // Use the very same sixteen rates, with every other pair flipped.
    let mut alternating = rates;
    for r in alternating.iter_mut().skip(1).step_by(2) {
        r.reverse();
    }
    equal.set_clock_rates(&alternating).unwrap();
    assert!(equal.audit(1., 1_000, Order::Front).is_err());
    let mut continuing = Run::new(equal, Order::Front);
    for _ in 0..1_000 {
        continuing.advance().unwrap();
    }
    let mut used = continuing.ring().clone();
    let snapshot = used.clone();
    assert!(used.set_clock_rates(&rates).is_err());
    assert_eq!(used, snapshot);
}

#[test]
fn interval_disorder_can_delay_deadlock_but_cannot_exceed_the_age_bound() {
    let base = loop_at(Some(211), 1. / 32.);
    let mut strand = base.clone();
    assert!(strand.set_clock_rates(&[[1., 1.]; 7]).is_err());
    assert!(strand.set_clock_rates(&[[f64::NAN, 1.]; 8]).is_err());
    assert!(strand.set_clock_rates(&[[1., -1.]; 8]).is_err());
    assert_eq!(base, strand);
    let bias = 0.002;
    let bound = (1. - bias * bias) / (2. * bias * 32.);
    strand
        .set_clock_rates(&[[1. - bias, 1. + bias]; 8])
        .unwrap();
    let mut completed = None;
    for order in [Order::Front, Order::Back, Order::Any(211)] {
        let mut run = Run::new(strand.clone(), order);
        let mut age = [0.; 8];
        let mut count = 0;
        while !run.blocked() && count < 5_000 {
            let e = run.advance().unwrap();
            age[e.edge] += e.elapsed[0];
            age[(e.edge + 1) % 8] += e.elapsed[1];
            count += 1;
        }
        assert!(run.blocked() && count > 0);
        assert!(age.iter().all(|&a| a <= bound));
        assert!((0..8).all(|i| run.ring().next_edge(i) == Some(i)));
        let end = (count, run.ring().clone());
        assert_eq!(*completed.get_or_insert_with(|| end.clone()), end);
    }
}
