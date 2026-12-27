#![forbid(unsafe_code)]

use aether_keel::{
    bench::{dark, expose, inquire, launch, stroke, twin, Route},
    fixtures::{prepare, prepare_road, PREPARATIONS},
    mechanics::{Body, Stop},
    ray::{Direction, Ray},
    survey::reach,
    Result,
};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 3e-12, "{a} vs {b}");
}

#[test]
fn an_entire_excursion_fits_between_samples() -> Result<()> {
    let r = twin(true);
    let s = r.advance(1. / 128., -8.)?;
    assert!(s.end.seated());
    assert_eq!(s.out, [7.25, -1.5]);
    let [die, seat] = s.impacts[..] else {
        panic!("missing events")
    };
    assert_eq!((die.kind, seat.kind), (Stop::Die, Stop::Seat));
    assert!(die.at > 0. && die.at < seat.at && seat.at < s.dt);
    near(die.after.hammer().v, die.after.die.v);
    near(die.impulse, die.after.die.momentum());
    near(s.end.drift * r.law.total(), -die.impulse);
    near(s.end.momentum(), r.momentum());
    near(
        s.end.energy() + s.spread + s.escaped + die.loss + seat.loss,
        r.energy() + s.incident,
    );
    assert!(s.spread > 0.);
    Ok(())
}

#[test]
fn no_sampling_clock_in_the_impulse_law() -> Result<()> {
    for name in PREPARATIONS {
        let r = prepare(name)?;
        let whole = r.advance(1. / 64., -8.)?;
        for n in [128, 256, 512, 1024, 4096] {
            let (end, log) = expose(r, n, |_| {})?;
            assert!(end.seated());
            near(end.center, whole.end.center);
            near(end.drift, whole.end.drift);
            near(end.die.x, whole.end.die.x);
            near(end.die.v, whole.end.die.v);
            near(log.mean_out + log.spread, whole.escaped + whole.spread);
            assert_eq!(log.contacts.len(), whole.impacts.len());
            for (a, b) in log.contacts.iter().zip(&whole.impacts) {
                assert_eq!(a.kind, b.kind);
                near(a.at, b.at);
                near(a.loss, b.loss);
            }
        }
    }
    Ok(())
}

#[test]
fn different_blows_equal_light_and_a_counterfeit() -> Result<()> {
    let a = twin(true);
    let tape = |name, n| {
        let mut light = Vec::new();
        let r = prepare(name)?;
        near(r.energy(), a.energy());
        near(r.momentum(), 0.);
        let (_, log) = expose(r, n, |x| light.push(x.map(f64::to_bits)))?;
        assert_eq!(log.events(Stop::Die).count(), usize::from(name == "toward"));
        Ok::<_, &'static str>(light)
    };
    for n in [64, 128, 256, 512, 4096] {
        let expected = tape("toward", n)?;
        for name in ["away", "drift", "aligned"] {
            assert_eq!(expected == tape(name, n)?, n <= 128);
        }
    }
    let query = |name| prepare_road(name, 128, 0.5).and_then(|(x, _)| inquire(x));
    let a = query("toward")?;
    let b = query("away")?;
    let c = query("drift")?;
    let d = query("aligned")?;
    assert!(a.turn.outgoing.unwrap().energy > b.turn.outgoing.unwrap().energy);
    assert_eq!(a.turn.outgoing, c.turn.outgoing);
    assert_ne!(a.outbound, c.outbound);
    assert_eq!(a.turn.outgoing, d.turn.outgoing);
    near(a.outbound, d.outbound);
    near(a.inbound, d.inbound);
    near(a.after.rig.die.x, d.after.rig.die.x);
    near(a.after.rig.center, d.after.rig.center);
    assert_eq!(a.after.rig.drift, d.after.rig.drift);
    assert!(a.after.rig.seated() && d.after.rig.seated());
    Ok(())
}

#[test]
fn closing_a_spring_is_not_a_second_impact() -> Result<()> {
    let road = stroke(111. / 64.);
    let x = launch(road, Route::Free, 1.5)?;
    let base = launch(road, Route::Diverted, 1.5)?;
    assert_eq!(base.record.events(Stop::Die).count(), 1);
    assert_eq!(x.before.rig, base.before.rig);
    assert!(x.before.rig.seated());
    assert_eq!(x.record.events(Stop::Die).count(), 2);
    let done = x.after.coast(16.)?;
    assert!(done.1.impacts.is_empty());
    assert!(done.0.rig.gap() > x.after.rig.gap());
    Ok(())
}

#[test]
fn same_axial_energies_opposite_answers() -> Result<()> {
    let trial = |i: f64, route| launch(stroke(i / 64.), route, 1.5);
    let a = trial(111., Route::Free)?;
    let b = trial(112., Route::Free)?;
    assert_eq!(a.send.outgoing, b.send.outgoing);
    assert_eq!(a.reflected, b.reflected);
    assert_eq!(a.escaped, b.escaped);
    assert_ne!(a.inbound, b.inbound);
    for (i, route, count) in [
        (111., Route::Free, 2),
        (111., Route::Ghost, 1),
        (112., Route::Free, 1),
        (112., Route::Scheduled, 2),
        (112., Route::Clamped, 2),
        (111., Route::Absorbed, 1),
    ] {
        let v = trial(i, route)?;
        assert!(v.after.rig.seated() && v.after.rig.die.v > v.after.rig.drift);
        assert_eq!(v.record.events(Stop::Die).count(), count);
        assert_eq!(
            v.record.events(Stop::Die).next().unwrap().at,
            a.record.contacts[0].at
        );
        near(v.residual, 0.);
        near(v.momentum_error, 0.);
        let free = trial(i, Route::Free)?;
        if matches!(route, Route::Clamped | Route::Free) {
            near(v.inbound, free.inbound);
            near(v.outbound, free.outbound);
            near(v.inbound * 4., v.before.rig.hammer().x + i / 64.);
        }
    }
    Ok(())
}

#[test]
fn an_independent_reach_threshold_over_two_material_sweeps() -> Result<()> {
    for energy in [0.72, 0.88] {
        let mut previous = None;
        let mut signs = [0; 2];
        for i in 1..=192 {
            let mut road = stroke(i as f64 / 64.);
            road.energy = energy;
            let v = launch(road, Route::Free, 1.5)?;
            assert!(v.after.rig.seated() && v.after.rig.die.v > v.after.rig.drift);
            near(v.residual, 0.);
            near(v.momentum_error, 0.);
            if let Some(a) = reach(&v) {
                assert_eq!(v.record.events(Stop::Die).count() == 2, a.margin > 0.);
                assert_eq!(v.outbound + v.inbound < a.critical_time, a.margin > 0.);
                signs[usize::from(a.margin > 0.)] += 1;
                if let Some(t) = previous {
                    near(t, a.critical_time)
                }
                previous = Some(a.critical_time);
            }
        }
        assert!(signs.iter().all(|count| *count >= 6));
    }
    Ok(())
}

#[test]
fn incoming_momentum_and_reflection_are_signed() -> Result<()> {
    for direction in [Direction::Left, Direction::Right] {
        for v in [-0.5, 0., 0.5] {
            let body = Body {
                mass: 0.25,
                x: 0.,
                v,
            };
            let ray = Ray {
                energy: 0.25,
                c: 4.,
                direction,
            };
            let tx = ray.emit(body)?;
            near(tx.after.momentum() + ray.momentum(), body.momentum());
            near(body.kinetic() + tx.cost, tx.after.kinetic() + ray.energy);
            let x = ray.reflect(body)?;
            let back = x.outgoing.unwrap();
            assert_ne!(back.direction, direction);
            near(
                body.momentum() + ray.momentum(),
                x.after.momentum() + back.momentum(),
            );
            near(body.kinetic() + ray.energy, x.after.kinetic() + back.energy);
            let rx = ray.absorb(body)?;
            near(body.kinetic() + ray.energy, rx.after.kinetic() + rx.heat);
        }
    }
    Ok(())
}

#[test]
fn later_contact_cannot_preempt_a_ray() -> Result<()> {
    let mut rig = stroke(1.).rig;
    rig.die.x = 1e-9;
    rig.die.v = -5e-11;
    let ray = Ray {
        energy: 0.125,
        c: 8.,
        direction: Direction::Right,
    };
    let step = ray.to_hammer(-1., rig)?;
    near(step.dt, 0.125);
    assert!(step.impacts.is_empty());
    assert!(rig.advance(32., 0.).is_err());
    Ok(())
}

#[test]
fn invalid_and_unresolved_cases_are_not_silence() {
    let mut r = twin(true);
    for h in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(r.advance(h, 0.).is_err());
    }
    assert!(r.advance(0.1, 2.).is_err());
    assert!(expose(r, 99, |_| {}).is_err());
    r.law.hammer = 0.;
    assert!(r.advance(0.1, 0.).is_err());
    let mut d = dark(false, 128, 0.5).unwrap();
    d.energy = 1.;
    assert!(inquire(d).is_err());
    d.energy = 1. / 8.;
    assert_eq!(inquire(d).unwrap_err(), "sustained die contact");
    d.end.x = 2.;
    assert!(d.coast(0.5).is_err());
    d = stroke(1.);
    d.end.v = 0.5;
    assert!(launch(d, Route::Clamped, 1.).is_err());
}

#[test]
fn the_aligned_pair_after_dark_coasting() -> Result<()> {
    for t in [0., 0.5] {
        let a = prepare_road("toward", 128, t)?.0;
        let b = prepare_road("aligned", 128, t)?.0;
        println!(
            "wait={t} identical={} center_difference={:e} die_difference={:e}",
            a.rig == b.rig,
            a.rig.center - b.rig.center,
            a.rig.die.x - b.rig.die.x
        );
        assert!(a.rig.seated() && b.rig.seated());
        assert_eq!(a.rig.drift, b.rig.drift);
        assert_eq!(a.rig.die.v, b.rig.die.v);
        assert_eq!(a.end, b.end);
        // Do not require two algebraically equal paths through floating point
        // arithmetic to round identically on every platform.
        assert!((a.rig.center - b.rig.center).abs() < 1e-15);
        assert!((a.rig.die.x - b.rig.die.x).abs() < 1e-15);
    }
    Ok(())
}

#[test]
fn translating_an_origin_and_boosting_every_body_are_different_operations() -> Result<()> {
    for l in [111, 112] {
        let mut base = stroke(l as f64 / 64.);
        let reference = launch(base, Route::Free, 1.5)?;
        for u in [-0.5, -1. / 16., 1. / 16., 0.5] {
            let mut r = base;
            r.rig.center += u;
            r.rig.die.x += u;
            r.end.x += u;
            let shifted = launch(r, Route::Free, 1.5)?;
            near(shifted.inbound, reference.inbound);
            assert_eq!(
                shifted.record.events(Stop::Die).count(),
                reference.record.events(Stop::Die).count()
            );
            let mut moving = base;
            moving.rig.drift = u;
            moving.rig.die.v = u;
            moving.end.v = u;
            let boosted = launch(moving, Route::Free, 1.5)?;
            near(
                boosted.record.contacts[0].loss,
                reference.record.contacts[0].loss,
            );
            assert_ne!(boosted.reflected.energy, reference.reflected.energy);
            if u.abs() == 1. / 16. {
                assert_eq!(
                    boosted.record.events(Stop::Die).count(),
                    if u < 0. { 1 } else { 2 }
                )
            }
        }
        base.rig.die.x = 4096.;
        let state = aether_keel::bench::Circuit::start(base)?.0;
        let lap = state.lap()?;
        assert!(lap.record.events(Stop::Die).next().is_none());
        let ghost = launch(stroke(l as f64 / 64.), Route::Ghost, 1.5)?;
        near(ghost.inbound, lap.record.duration - lap.turn);
    }
    Ok(())
}

#[test]
fn closing_the_exit_exposes_a_second_difference() -> Result<()> {
    use aether_keel::bench::Circuit;
    let go = |l| {
        let r = stroke(l as f64 / 64.);
        let open = launch(r, Route::Free, 1.5)?;
        let (start, tx) = Circuit::start(r)?;
        let first = start.lap()?;
        near(tx.cost, open.send.cost);
        near(first.record.duration, open.inbound + open.outbound);
        assert_eq!(first.next.section().energy, open.escaped.unwrap().energy);
        let second = first.next.lap()?;
        assert_eq!(
            second.record.events(Stop::Die).count(),
            usize::from(l == 111)
        );
        let third = second.next.lap()?;
        near(third.next.momentum(), 0.);
        assert_eq!(third.next.lap().unwrap_err(), "three-body contact");
        Ok::<_, &'static str>((first.next.section().energy, second.next.section().energy))
    };
    let (a, c) = go(111)?;
    let (b, d) = go(112)?;
    assert_eq!(a, b);
    assert!(c > d);
    Ok(())
}

#[test]
fn change_only_the_die_after_the_first_lap() -> Result<()> {
    use aether_keel::bench::Circuit;
    let one = |l| Ok::<_, &'static str>(Circuit::start(stroke(l as f64 / 64.))?.0.lap()?.next);
    let short = one(111)?;
    let long = one(112)?;
    let mut outgoing = vec![];
    for start in [short, long] {
        let mut at = vec![];
        for reference in [short, long] {
            let mut wave = start.section();
            wave.rig.die.x = wave.rig.hammer().x + reference.section().rig.gap();
            let resumed = Circuit::from_section(wave)?;
            assert_eq!(start.energy(), resumed.energy());
            assert_eq!(start.momentum(), resumed.momentum());
            let x = resumed.lap()?;
            assert_eq!(
                x.record.events(Stop::Die).count(),
                usize::from(reference.section().length() == short.section().length())
            );
            outgoing.push(x.next.section().energy);
            at.push(x);
        }
        assert_eq!(at[0].turn, at[1].turn);
        assert_eq!(at[0].back, at[1].back);
        assert!(at[0].hammer_on_arrival.v < at[1].hammer_on_arrival.v);
        assert!(at[0].record.duration < at[1].record.duration);
        assert!(at[0].next.section().energy > at[1].next.section().energy);
    }
    // A miss on the shorter span still outshines a hit on the longer one.
    assert!(outgoing[1] > outgoing[2]);
    let mut empty = short.section();
    empty.energy = 0.;
    assert!(Circuit::from_section(empty).is_err());
    Ok(())
}

#[test]
fn a_closed_road_can_lose_light_without_useful_work() -> Result<()> {
    let mut r = stroke(8.);
    r.energy = 1. / 128.;
    r.rig.die.x = 4096.;
    r.rig.law.side = 0.5;
    let (mut state, tx) = aether_keel::bench::Circuit::start(r)?;
    let mut spent = 0.;
    let mut period = 4.;
    for _ in 0..32 {
        let x = state.lap()?;
        assert!(x.seated_on_arrival && x.record.events(Stop::Die).next().is_none());
        assert!(x.record.duration > period);
        assert!(x.next.section().energy < state.section().energy);
        period = x.record.duration;
        spent += x.record.energy_out();
        state = x.next;
        near(state.energy() + spent, tx.cost);
        near(state.momentum(), 0.);
    }
    Ok(())
}
