#![forbid(unsafe_code)]
use aether_toll::{
    contact::{Material, Motion},
    instrument::{alarm, repeat},
    lab::{run, screened, Pulse},
    loopback::{End, Mount},
    Result,
};

const FIRST: Pulse = Pulse::new(0., 0.25, 1.);
#[test]
fn exactly_at_rest_a_second_blow_comes_from_the_road() -> Result<()> {
    for n in [128, 512, 2048] {
        let spec = repeat();
        let mut at_rest = 0;
        let r = run(spec, n, 32., &[FIRST], |t, s| {
            if (2.5..4.).contains(&t) {
                assert_eq!(s.step.after, Motion::default());
                assert_eq!(s.incident, [0.; 2]);
                at_rest += 1;
            }
        })?;
        assert_eq!(at_rest, 3 * n / 2);
        assert_eq!(r.strikes.len(), 2);
        assert_eq!(r.first_return, Some(4.));
        let (body, energy) = r.before_return.unwrap();
        assert_eq!(body, Motion::default());
        assert!(energy > spec.law.lift() && r.bounded(spec.law));
        assert!(r.strikes[0].time < 0.25 && r.seats[0].time < 2.5 && r.strikes[1].time > 4.);
        assert!(r.residual().abs() < 1e-11);
        let off = run(
            Mount {
                end: End::DUMP,
                ..spec
            },
            n,
            32.,
            &[FIRST],
            |_, _| {},
        )?;
        assert_eq!(off.strikes.len(), 1);
        assert_eq!(off.strikes[0].time, r.strikes[0].time);
        assert_eq!(off.live(), 0.);
    }
    Ok(())
}

#[test]
fn the_light_that_precedes_the_first_payment_suffices() -> Result<()> {
    for n in [256, 1024] {
        let spec = repeat();
        let all = run(spec, n, 16., &[FIRST], |_, _| {})?;
        let j = (all.strikes[0].time * n as f64).floor();
        for cut in 0..4 {
            let r = screened(
                spec,
                n,
                32.,
                &[FIRST],
                |t| match cut {
                    0 => t * (n as f64) < j,
                    1 => t * (n as f64) == j,
                    2 => t * (n as f64) > j,
                    _ => false,
                },
                |_, _| {},
            )?;
            assert_eq!(r.strikes.len(), if cut == 0 { 2 } else { 1 });
            assert!(r.bounded(spec.law) && r.book.screen > 0.);
            assert_eq!(r.strikes[0].time, all.strikes[0].time);
            if cut > 0 {
                assert!(r.before_return.unwrap().1 < spec.law.lift());
            }
        }
    }
    Ok(())
}

#[test]
fn a_later_illumination_can_remove_the_only_impact() -> Result<()> {
    let s = alarm();
    let prep = Pulse::new(0., 0.25, 21. / 32.);
    for (t, v, hits) in [
        (4., 0., 1),
        (4., -0.25, 0),
        (4., 0.25, 1),
        (3., -0.25, 1),
        (4.25, -0.25, 1),
    ] {
        let r = run(s, 512, 32., &[prep, Pulse::new(t, 0.25, v)], |_, _| {})?;
        assert_eq!(r.strikes.len(), hits);
        assert!(r.bounded(s.law));
        if hits > 0 {
            assert!(r.strikes[0].time > 4.);
        }
    }
    for v in [prep, Pulse::new(0., 0.25, -0.25)] {
        let off = run(
            Mount {
                end: End::DUMP,
                ..s
            },
            512,
            8.,
            &[v],
            |_, _| {},
        )?;
        assert!(off.strikes.is_empty() && off.bounded(s.law));
    }
    Ok(())
}

#[test]
fn cold_replay_of_the_incident_light_has_no_first_strike() -> Result<()> {
    let spec = repeat();
    let mut tape = vec![];
    let r = run(spec, 512, 12., &[FIRST], |t, s| {
        if t >= 4. {
            tape.push(s)
        }
    })?;
    let cold = spec.law.contact()?;
    let mut x = Motion::default();
    let mut responses = vec![];
    for (j, s) in tape.into_iter().enumerate() {
        let q = cold.advance(x, s.incident, 1. / 512.)?;
        x = q.after;
        assert_eq!(s.step.out, q.out);
        assert_eq!(s.step.after, q.after);
        if let Some(d) = q.die {
            responses.push(4. + j as f64 / 512. + d.offset);
        }
    }
    assert_eq!(responses, [r.strikes[1].time]);
    Ok(())
}

#[test]
fn a_finite_seat_is_different_from_waiting_for_a_spring() -> Result<()> {
    let rest = Material::default();
    let exposure = [Pulse::new(0., 0.25, 0.5), Pulse::new(4., 0.25, 0.5)];
    for law in [
        rest,
        Material {
            preload: 0.,
            ..rest
        },
        Material {
            preload: 0.,
            stiffness: 0.,
            ..rest
        },
    ] {
        let r = run(
            Mount {
                law,
                length: 2.,
                end: End::DUMP,
            },
            512,
            12.,
            &exposure,
            |_, _| {},
        )?;
        let before = r.before_return.unwrap().0;
        if law.preload > 0. {
            assert_eq!(before, Motion::default());
            assert_eq!(r.strikes[0].energy, r.strikes[1].energy);
        } else if law.stiffness > 0. {
            assert!(before.x > 0. && before.v < 0. && r.seats.is_empty());
        } else {
            assert_eq!(before.x, law.throw);
            assert_eq!(r.strikes.len(), 1);
        }
    }
    Ok(())
}
