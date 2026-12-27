#![forbid(unsafe_code)]

use aether_toll::{
    contact::Motion,
    instrument::{twins, TWIN_HORIZON},
    lab::{prepared, Trial},
    loopback::End,
    Result,
};

fn record(n: usize, toward: bool, end: End) -> Result<(Trial, Vec<[u64; 4]>)> {
    let (mut spec, motion, pulse) = twins(toward);
    spec.end = end;
    let mut tape = Vec::new();
    let r = prepared(
        spec,
        n,
        motion,
        TWIN_HORIZON as f64,
        &[pulse],
        |_| true,
        |_, s| {
            let [a, r] = s.incident;
            let [b, w] = s.step.out;
            tape.push([a, r, b, w].map(f64::to_bits));
        },
    )?;
    assert_eq!(r.before_return.unwrap().0, Motion::default());
    assert_eq!(r.initial, spec.law.energy(motion));
    assert_eq!(r.book.input, 1.);
    assert!(r.residual().abs() < 1e-10 && r.bounded(spec.law));
    Ok((r, tape))
}

#[test]
fn every_optical_strip_agrees_while_the_same_blow_has_two_ordinals() -> Result<()> {
    for n in [64, 128] {
        let (a, first) = record(n, true, End::Load(31.))?;
        let (b, second) = record(n, false, End::Load(31.))?;
        assert_eq!(first.len(), TWIN_HORIZON * n);
        assert_eq!(a.initial, b.initial);
        assert!(a.seats[0].time < 1. / n as f64 && b.seats[0].time < 1. / n as f64);
        assert!(first == second);
        let u = -3. * n as f64 / 512.;
        assert_eq!(first[0], [-8., 0., u + 8., 2. * u].map(f64::to_bits));
        assert_eq!((a.strikes.len(), b.strikes.len()), (2, 1));
        assert!(a.strikes[0].time < a.seats[0].time);
        assert!(b.strikes[0].time > 4.);
        assert_eq!(a.strikes[1].time, b.strikes[0].time);
        assert_eq!(a.strikes[1].energy, b.strikes[0].energy);
        assert_eq!(a.live(), b.live());
        // The unseen energy is partitioned differently in the two baths.
        let lost = |r: &Trial| r.book.seat + r.book.die + r.book.spread;
        assert!((lost(&a) - lost(&b)).abs() < 1e-11);
        assert!(a.book.die > b.book.die && a.book.seat < b.book.seat);
    }
    Ok(())
}

#[test]
fn refining_the_light_resolves_the_two_launches() -> Result<()> {
    for n in [256, 512] {
        let (a, one) = record(n, true, End::Load(31.))?;
        let (b, two) = record(n, false, End::Load(31.))?;
        assert_ne!(one[0], two[0]);
        assert!(one[4 * n..] != two[4 * n..]);
        assert_ne!(a.strikes[1].time, b.strikes[0].time);
    }
    Ok(())
}

#[test]
fn withholding_the_return_removes_the_common_blow() -> Result<()> {
    for end in [End::DUMP, End::Load(15.), End::Load(1. / 31.)] {
        let (a, one) = record(128, true, end)?;
        let (b, two) = record(128, false, end)?;
        assert!(one == two);
        assert_eq!((a.strikes.len(), b.strikes.len()), (1, 0));
    }
    Ok(())
}

#[test]
fn an_invalid_launch_cannot_seed_the_lines() {
    let (spec, _, _) = twins(true);
    for initial in [
        Motion { x: 0., v: -1. },
        Motion {
            x: spec.law.throw,
            v: 1.,
        },
        Motion { x: -1., v: 0. },
        Motion { x: f64::NAN, v: 1. },
        Motion {
            x: 0.,
            v: f64::INFINITY,
        },
    ] {
        assert!(spec.start(128, initial).is_err());
    }
}
