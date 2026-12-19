//! Short mechanical and causal checks, no archived data.
use super::medium::{release, Field, Mesh, Release, A, B, FAR};
use super::station::Station;
use super::world::{seeds, Past, LAMPS};
use super::Result;
use aether_optics::matter::Site;
use std::f64::consts::TAU;

fn tilt(turn: f64, angle: f64, scale: f64) -> [f64; 3] {
    let r = (1. - angle * angle).sqrt() * scale;
    [
        r * (turn * TAU).cos(),
        r * (turn * TAU).sin(),
        scale * angle,
    ]
}

#[test]
fn local_origin_and_sampling_use_only_the_rotor() -> Result {
    for (phase, rate, scale) in [(0., 0.014, 0.6), (0.39, 0.027, 2.)] {
        let mut eye = Station::arm(tilt(phase, 0., scale), 0.5)?;
        let mut first = None;
        for n in 1..=220 {
            let t = n as f64 * rate;
            let signal = first.map_or(0., |start| (t - start) * 0.1);
            if eye.observe(tilt(phase + t, signal, scale))? {
                assert!(first.replace(t).is_none());
                assert!((0.5..0.5 + rate).contains(&t));
            }
            if let Some(samples) = eye.trace() {
                for (j, s) in samples.iter().enumerate() {
                    assert!((s - (j + 1) as f64 / 320.).abs() < 1e-13);
                }
                break;
            }
        }
        assert!(eye.trace().is_some());
        assert!(eye.set_alarm(1.).is_err());
    }
    let mut eye = Station::arm([1., 0., 0.], 0.1)?;
    assert!(eye.observe([0., 0., 0.]).is_err());
    assert!(eye.trace().is_none());
    Ok(())
}

#[test]
fn turning_an_already_tilted_rotor_is_reversible_and_does_no_work() -> Result {
    for cube in [false, true] {
        let m = Mesh {
            cube,
            width: 4.,
            ..Mesh::sheet(9, 12)
        };
        let mut f = Field::from_fn(m, |p| Site {
            q: [0.55, p[1] * 0.04, 0.04],
            p: [-0.03, 0.6, 0.11],
            w: 0.1 * p[0],
            rate: 0.2,
        })?;
        let old = f.clone();
        let action = Release {
            centre: [0.; 3],
            radius: 1.6,
            angle: 0.6,
        };
        assert!(release(&mut f, &[action, action]).is_err());
        assert_eq!(old.sites(), f.sites());
        release(&mut f, &[action])?;
        assert!((f.balance().energy - old.balance().energy).abs() < 1e-12);
        assert!(f.balance().spin < old.balance().spin);
        for (a, b) in f.sites().iter().zip(old.sites()) {
            assert_eq!((a.q, a.w, a.rate), (b.q, b.w, b.rate));
            let norm = |s: &Site| s.p.iter().map(|x| x * x).sum::<f64>();
            assert!((norm(a) - norm(b)).abs() < 1e-14);
        }
        release(
            &mut f,
            &[Release {
                angle: -action.angle,
                ..action
            }],
        )?;
        for (a, b) in f.sites().iter().zip(old.sites()) {
            assert!(a.p.iter().zip(b.p).all(|(p, q)| (p - q).abs() < 1e-14));
        }
        assert!(f.copy_with(Mesh { n: 5, ..m }, |_, s| s).is_err());
    }
    Ok(())
}

#[test]
fn light_needs_an_inhomogeneous_coupled_motion() -> Result {
    let m = Mesh {
        width: 12.,
        ..Mesh::sheet(25, 8)
    };
    for (bump, pz, g, bright) in [
        (0., 0.01, 0.4, false),
        (0.01, 0., 0.4, false),
        (0.01, 0.01, 0., false),
        (0.01, 0.01, 0.4, true),
    ] {
        let mut k = m;
        k.law.coupling = g;
        let mut f = k.start(&[([0.; 3], bump)])?.copy_with(k, |_, mut s| {
            s.p[2] = pz;
            s
        })?;
        assert_eq!(f.balance().light, 0.);
        for _ in 0..16 {
            f.step(k.dt())?;
        }
        assert_eq!(f.sites().iter().any(|s| s.rate != 0.), bright);
    }
    Ok(())
}

#[test]
fn two_distinct_histories_can_match_at_both_moving_stations() -> Result {
    let m = Mesh {
        width: 30.,
        ..Mesh::sheet(41, 5)
    };
    let start = m.grow(&seeds(FAR))?;
    let mut plus = Past::start(m, &start, FAR, 0.9, 0.)?;
    let mut minus = Past::start(m, &start, FAR, -0.9, 0.)?;
    plus.wait(12 * m.ticks)?;
    minus.wait(12 * m.ticks)?;
    assert_ne!(plus.field.sites(), minus.field.sites());
    let (x, d) = plus.go(LAMPS)?;
    let (y, e) = minus.go(LAMPS.map(|mut lamp| {
        lamp.skew *= -1.;
        lamp
    }))?;
    for audit in [d, e] {
        assert_eq!(audit.dark, 0.);
        assert_eq!(audit.pre_tilt, 0.);
        assert!(audit.old_light > 0.);
        assert_ne!(audit.opened[0], audit.opened[1]);
        assert!(audit.spin_drift.abs() < 1e-11);
    }
    for k in 0..2 {
        assert!(x[k].iter().any(|v| v.abs() > 1e-4));
        assert!(x[k].iter().zip(y[k]).all(|(u, v)| (u - v).abs() < 1e-12));
    }

    // A later decision can feed back into the same field. A rule with
    // access to just this record cannot distinguish mirrored worlds
    // when the offset within each device is mirrored as well.
    let vote = |trace: &super::trace::Trace| Ok(trace[0] > 0.);
    let talk = |p: &Past, sign: f64| {
        let lamps = LAMPS.map(|mut l| {
            l.skew *= sign;
            l
        });
        let replies = lamps.map(|mut l| {
            l.alarm = 2.5;
            (&vote as super::world::Verdict, l)
        });
        p.travel(lamps, Some(replies))
    };
    let one = talk(&plus, 1.)?;
    let two = talk(&minus, -1.)?;
    assert_eq!(one.first, x);
    assert_eq!(two.first, y);
    assert_eq!(one.bits, two.bits);
    assert_eq!(one.reply_steps, two.reply_steps);
    assert!(one.completed.iter().max() < one.reply_steps.iter().min());
    for (a, b) in one.report.unwrap().iter().zip(two.report.unwrap()) {
        assert!(a.iter().zip(b).all(|(u, v)| (u - v).abs() < 1e-11));
    }
    Ok(())
}

#[test]
fn swapping_identical_concentrations_swaps_the_records() -> Result {
    let m = Mesh {
        width: 30.,
        ..Mesh::sheet(41, 5)
    };
    let start = m.grow(&[(A, 0.01), (B, 0.01)])?;
    let p = Past::start(m, &start, FAR, 0., 0.)?;
    let sender = LAMPS[0];
    let silent = super::world::Lamp {
        angle: 0.,
        ..sender
    };
    let (left, _) = p.go([sender, silent])?;
    let (right, _) = p.go([silent, sender])?;
    assert!(left[1].iter().any(|s| s.abs() > 1e-6));
    for k in 0..2 {
        assert!(left[k]
            .iter()
            .zip(right[1 - k])
            .all(|(x, y)| (x - y).abs() < 1e-11));
    }
    Ok(())
}
