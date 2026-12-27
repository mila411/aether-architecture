#![forbid(unsafe_code)]
use aether_keel::{
    bench::{launch, stroke, Route},
    fixtures::{apply, ask, prepare_road, receipt, scale, WEAK},
    mechanics::{Body, Stop},
    ray::ping,
    release::{meeting, release},
    Result,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} vs {b}")
}

#[test]
fn no_lamp_or_stroke_counter_lights_the_end() -> Result<()> {
    let (mut r, _) = prepare_road("toward", 128, 0.)?;
    let (mut miss, _) = prepare_road("away", 128, 0.)?;
    for p in [&mut r, &mut miss] {
        p.end.mass = 1. / 64.;
        p.energy = 0.;
    }
    let x = meeting(r)?.unwrap();
    assert!(x.time > 2.6 && x.time < 2.7);
    assert!(meeting(miss)?.is_none());
    let quiet = release(miss, 128, |s| assert_eq!(s, [0.; 2]))?;
    assert_eq!(quiet.record.energy_out(), 0.);
    let low = release(r, 16, |s| assert_eq!(s, [0.; 2]))?;
    assert_eq!(low.record.mean_out, 0.);
    assert!(low.record.spread > 0.);
    let mut count = 0;
    let high = release(r, 128, |s| count += usize::from(s[0] != 0.))?;
    assert_eq!(count, 6);
    assert_eq!(high.record.events(Stop::Seat).count(), 1);
    assert_eq!(high.record.events(Stop::Die).count(), 0);
    close(low.record.spread, high.record.mean_out + high.record.spread);
    close(high.after.rig.energy(), low.after.rig.energy());
    close(high.residual, 0.);
    close(high.momentum_error, 0.);
    r.end.x -= 0.018;
    let later = release(r, 16, |_| {})?;
    assert!(later.record.mean_out > 0.);
    close(
        later.record.spread + later.record.mean_out,
        low.record.spread,
    );
    Ok(())
}

#[test]
fn history_changes_the_answer_but_is_not_the_answer() -> Result<()> {
    for (name, energy, tag, counts) in [
        ("toward", WEAK, "W", [1, 0, 0]),
        ("away", WEAK, "T", [0, 0, 1]),
        ("aligned", WEAK, "W", [0, 0, 0]),
        ("away", 0.5, "T", [0, 1, 1]),
    ] {
        let (old, read) = ask(name, energy)?;
        let received = read.turn.outgoing.unwrap().energy;
        assert_eq!(receipt(energy, received)?, tag);
        let result = apply(read.after, if tag == "W" { "original" } else { "copy" })?;
        assert_eq!(
            [
                old.events(Stop::Die).count(),
                read.record.events(Stop::Die).count(),
                result.during_copy
            ],
            counts
        );
        assert_eq!(result.during_tail, 0);
        assert!(result.rest.rig.seated() && result.rest.rig.die.v > result.rest.rig.drift);
        assert_eq!(result.cost > 0., tag == "T");
        close(result.residual, 0.);
        close(read.momentum_error, 0.);
    }
    Ok(())
}

#[test]
fn common_mode_cancels_but_order_moves_the_reader() -> Result<()> {
    for name in ["toward", "away"] {
        let tied = scale(name, name, 1.)?.compare()?;
        assert_eq!(tied.reader.v, 0.);
        assert_eq!(tied.reader.x, 0.);
        let early = scale(name, name, 0.5)?.compare()?;
        let late = scale(name, name, 1.5)?.compare()?;
        assert_eq!(early.reader.v, 0.);
        assert!(early.reader.x > 0. && late.reader.x < 0.);
        close(early.reader.x, -late.reader.x);
        assert!(early.received_at[1] < tied.received_at[1]);
        close(early.residual, 0.);
        close(late.momentum_error, 0.);
    }
    Ok(())
}

#[test]
fn arrival_order_and_final_direction_are_independent() -> Result<()> {
    let a = scale("toward", "away", 1.)?.compare()?;
    let b = scale("away", "toward", 1.)?.compare()?;
    let c = scale("toward", "away", 1.5)?.compare()?;
    let alias = scale("aligned", "away", 1.)?.compare()?;
    assert!(a.reader.v > 0. && a.reader.x > 0. && c.reader.x < 0.);
    assert!(a.reader.kinetic() > 0.);
    close(a.reader.v, -b.reader.v);
    close(a.reader.v, c.reader.v);
    close(a.reader.v, alias.reader.v);
    close(a.reader.momentum(), (a.returned[0] - a.returned[1]) / 8.);
    let mut false_positive = scale("away", "away", 1.)?;
    false_positive.light[0] *= 1.05;
    assert!(false_positive.compare()?.reader.v > 0.);
    let lamp = Body {
        mass: 0.5,
        x: -0.25,
        v: 0.,
    };
    let l = ping(lamp, a.reader, 8., WEAK / 16.)?;
    let r = ping(lamp, b.reader, 8., WEAK / 16.)?;
    assert!(l.returned < r.returned);
    assert_ne!(l.target.v, a.reader.v);
    Ok(())
}

#[test]
fn the_end_only_changes_the_next_flight_time() -> Result<()> {
    let r = stroke(112. / 64.);
    let free = launch(r, Route::Free, 1.5)?;
    let held = launch(r, Route::Clamped, 1.5)?;
    assert_eq!(free.inbound, held.inbound);
    assert!(free.before.end.v < 0. && held.before.end.v == 0.);
    assert!(free.reflected.energy < held.reflected.energy);
    let echo = |mut body: Body| {
        body.x = 0.;
        ping(
            Body {
                mass: 0.5,
                x: -1.,
                v: 0.,
            },
            body,
            4.,
            WEAK,
        )
    };
    let x = echo(free.after.end)?;
    let y = echo(held.after.end)?;
    assert!(x.returned > y.returned && x.time < y.time);
    Ok(())
}

#[test]
fn the_first_question_can_reverse_the_second_answer() -> Result<()> {
    let target = scale("away", "toward", 1.)?.compare()?.reader;
    assert!(target.v < 0.);
    let lamp = Body {
        mass: 0.5,
        x: -0.25,
        v: 0.,
    };
    let reversal = target.mass * (-target.v * 8. - target.v.powi(2) / 2.) / 2.;
    for divisor in [16., 32., 64.] {
        let e = WEAK / divisor;
        let a = ping(lamp, target, 8., e)?;
        assert!(a.returned > e);
        assert_eq!(a.target.v > 0., e > reversal);
        let b = ping(a.lamp, a.target, 8., e)?;
        assert_eq!(b.returned < e, divisor == 16.);
        close(target.momentum(), b.lamp.momentum() + b.target.momentum());
        assert!(b.cost > a.cost);
    }
    Ok(())
}

#[test]
fn a_later_boundary_cannot_veto_the_dark_interval() -> Result<()> {
    let (mut road, _) = prepare_road("toward", 128, 0.)?;
    road.end.x = -2.;
    assert!(meeting(road).is_err());
    let x = release(road, 128, |a| assert_eq!(a, [0.; 2]))?;
    assert!(x.touch.is_none() && x.after.length() > 0.);
    Ok(())
}

#[test]
fn the_first_return_can_rescue_a_late_second_one() -> Result<()> {
    use aether_keel::balance::{place, Scale};
    let mut rig = stroke(1.).rig;
    rig.die.v = 0.1;
    let mut s = Scale {
        arms: [place(rig, 1024.2), place(rig, 1.)],
        reader: Body {
            mass: 1. / 128.,
            x: 0.,
            v: 0.,
        },
        c: 8.,
        light: [WEAK; 2],
    };
    assert!(2. * s.arms[0].hammer().x / s.c > 256.);
    let a = s.compare()?;
    assert!(a.received_at[0] > 255. && a.received_at[0] < 256.);
    assert_eq!(a.received_at[1], 0.25);
    s.arms[0] = place(rig, 1026.);
    assert!(s.compare().is_err());
    Ok(())
}
