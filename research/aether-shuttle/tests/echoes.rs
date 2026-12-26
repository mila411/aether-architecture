#![forbid(unsafe_code)]
use aether_shuttle::{
    combined::{joint, Method, PRICE},
    echo::*,
};
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-10 * (1. + a.abs()), "{a} {b}")
}

const SHARE: f64 = 1. / 128.;
fn sequence(m: Mirror) -> Vec<Echo> {
    let mut t = Train::default();
    [Pulse::FIRST, Pulse::CHALLENGE, Pulse::THIRD]
        .iter()
        .map(|p| m.send(&mut t, *p, SHARE).unwrap())
        .collect()
}
#[test]
fn two_local_ramps_separate_two_linear_drags_a_third_can_disprove_both() {
    let a = sequence(Mirror::MOVING);
    let b = sequence(Mirror::TWIN);
    let c = sequence(Mirror::LAYER);
    let read = |xs: &[Echo]| infer(&xs.iter().map(|e| e.meter).collect::<Vec<_>>(), SHARE);
    for e in [a[0], b[0], c[0]] {
        close(e.returned, 0.5);
        close(e.front, 3.);
        close(e.end, 5.5);
        assert!(read(&[e]).is_none() && read(&[e, e]).is_none());
    }
    for (ms, u, m) in [(&a, 1. / 3., 8. / 27.), (&b, 0., 5. / 12.)] {
        let v = read(ms).unwrap();
        assert!(v.accepted());
        close(v.drift, u);
        close(v.mobility, m);
    }
    let v = read(&c[..2]).unwrap();
    assert!(v.accepted());
    close(v.drift, 1. / 3.);
    assert!(read(&c).unwrap().residual > 0.1);
    let work = |s: &[Echo]| s.iter().take(2).map(|e| e.returned).sum::<f64>();
    assert!(work(&a) < 1. && work(&b) * (1. - SHARE) > 1. && work(&b) * (1. - SHARE * 2.) < 1.);
}
#[test]
fn no_fit_is_returned_for_a_missing_or_inconsistent_meter() {
    let v = sequence(Mirror::MOVING);
    let a = v[0].meter;
    let b = v[1].meter;
    for s in [0., -1., f64::NAN, 2., 1e-6] {
        assert!(infer(&[a, b], s).is_none());
    }
    assert!(infer(&[a, b, Reading::default()], SHARE).is_none());
    assert!(match_speed(a, a, SHARE).is_none());
    assert!(match_speed(a, b, SHARE).is_none());
    assert!(balance(Mirror::TWIN, 1., SHARE, 36)
        .unwrap()
        .last()
        .unwrap()
        .inference
        .is_none());
    let mut t = Train::default();
    assert!(Mirror::MOVING.send(&mut t, Pulse::FIRST, 2.).is_err());
    assert_eq!(t.sent_at, 0.);
}
#[test]
fn hidden_mobility_and_sign_are_recovered_without_a_flight_or_a_date() {
    for u in [-0.6, -0.25, 0., 0.25, 0.6] {
        for k in [0.02, 0.25, 1.] {
            for r in [0.25, 0.75, 1.] {
                let m = Mirror {
                    span: aether_shuttle::flight::Span {
                        drift: u,
                        length: 1.25,
                    },
                    drag: Drag::Constant(k),
                    reflection: r,
                };
                let data = sequence(m);
                for e in &data {
                    assert!(e.peak_error < 1e-12 && e.slider_heat > 0. && e.lost >= 0.)
                }
                let readings = data.iter().map(|e| e.meter).collect::<Vec<_>>();
                let estimate = infer(&readings, SHARE).unwrap();
                assert!(estimate.accepted());
                close(estimate.drift, u);
                close(estimate.mobility, k);
            }
        }
    }
}
#[test]
fn a_stationary_optical_brake_copies_the_whole_left_hand_waveform() {
    for (other, linear) in [(Mirror::SOFT, false), (Mirror::BRAKE, true)] {
        let (mut t, mut s) = (Train::default(), Train::default());
        for i in 0..75 {
            let r = if linear {
                0.2 + 0.05 * ((i * 13) % 17) as f64
            } else {
                1.
            };
            let p = Pulse {
                intensity: 0.1 + ((i * 29) % 19) as f64 / 5.,
                energy: 0.1 + ((i * 11) % 17) as f64 / 24.,
            };
            if i == 30 {
                t.sent_at += 11.;
                s.sent_at += 11.;
            }
            let a = Mirror {
                reflection: r,
                ..Mirror::MOVING
            }
            .send(&mut t, p, SHARE)
            .unwrap();
            let b = Mirror {
                reflection: r,
                ..other
            }
            .send(&mut s, p, SHARE)
            .unwrap();
            close(a.front, b.front);
            close(a.end, b.end);
            close(a.returned, b.returned);
            for (x, y) in a.meter.values().into_iter().zip(b.meter.values()) {
                close(x, y);
            }
            assert!((a.encounter - b.encounter).abs() > 0.3);
        }
    }
}
#[test]
fn a_change_of_polarization_breaks_one_imitation_but_preserves_another() {
    for (m, u) in [
        (Mirror::MOVING, 1. / 3.),
        (Mirror::TWIN, 0.),
        (Mirror::SOFT, 0.),
        (Mirror::BRAKE, 1. / 3.),
    ] {
        let h = balance(m, 0.5, SHARE, 36).unwrap();
        let v = h.last().unwrap();
        assert!(v.difference.abs() < 1e-9);
        assert!((v.inference.unwrap() - u).abs() < 1e-7);
        assert!(h
            .windows(2)
            .all(|x| x[0].echo.end < x[1].echo.front && x[0].echo.extension < x[1].echo.extension));
        let incomplete = balance(m, 0.5, SHARE, 4).unwrap();
        assert!(incomplete.iter().all(|v| v.inference.is_none()));
    }
}
#[test]
fn the_mirror_can_ask_its_own_second_question() {
    for m in [Mirror::MOVING, Mirror::TWIN] {
        let ring = circulate(m, 0.5, 12).unwrap();
        let mut heat = 0.;
        let mut end = 1.25;
        for b in &ring {
            close(b.echo.front - end, 1.75);
            end = b.echo.end;
            heat += b.echo.slider_heat + b.echo.lost;
            close(b.stored + b.next.energy + heat, 1.);
        }
        let data = ring
            .iter()
            .take(2)
            .map(|b| b.echo.meter)
            .collect::<Vec<_>>();
        close(infer(&data, 0.5).unwrap().drift, m.span.drift);
        assert!(ring[7].stored < PRICE);
        if m.span.drift > 0. {
            assert!(ring[8].stored > PRICE)
        } else {
            assert!(ring[7].stored + ring[7].next.energy < PRICE)
        }
    }
    assert!(circulate(Mirror::LAYER, 0.5, 8).is_err());
}
#[test]
fn a_paid_answer_changes_which_two_events_are_paired() {
    for method in [Method::Ring, Method::Servo] {
        let k = match method {
            Method::Ring => 8,
            Method::Servo => 40,
        };
        let j = |m, k| joint(m, method, k, 128).unwrap();
        let a = j(Mirror::MOVING, k);
        let b = j(Mirror::BRAKE, k);
        let c = j(Mirror::TWIN, k);
        assert!(j(Mirror::MOVING, 3).local.estimate.is_none());
        close(a.read_at, b.read_at);
        close(a.local.far, b.local.far);
        close(a.local.assigned.unwrap(), b.local.assigned.unwrap());
        assert!((a.actual - b.actual).abs() > 0.13);
        assert!((a.local.assigned.unwrap() - a.actual).abs() < 0.001);
        assert!((c.local.assigned.unwrap() - c.actual).abs() < 0.001);
        assert!((b.local.assigned.unwrap() - b.actual).abs() > 0.13);
        assert!((b.local.midpoint - b.actual).abs() < 0.001);
    }
}
#[test]
fn a_local_pitch_races_a_local_shaft() {
    let j = |m, k| joint(m, Method::Ring, k, 128).unwrap().wire().unwrap();
    for m in [Mirror::MOVING, Mirror::SOFT, Mirror::BRAKE] {
        assert_eq!(j(m, 8), "TW");
        assert_eq!(j(m, 16), "WT");
    }
    assert_eq!(j(Mirror::TWIN, 16), "T");
}

#[test]
fn the_same_near_return_pays_different_shafts_at_the_other_end() {
    let trial = |m| {
        Mirror {
            reflection: 0.5,
            ..m
        }
        .send(
            &mut Train::default(),
            Pulse {
                intensity: 16. / 17.,
                energy: 1.,
            },
            SHARE,
        )
        .unwrap()
    };
    let (a, b) = (trial(Mirror::MOVING), trial(Mirror::BRAKE));
    close(a.front, b.front);
    close(a.end, b.end);
    for e in [a, b] {
        close(e.returned, 1. / 8.);
        close(e.tip.absorbed + e.tip.drag_work, 7. / 8.);
        close(e.tip.absorbed, e.lost);
        close(e.tip.drag_work, e.slider_heat);
    }
    close(a.tip.absorbed, 9. / 20.);
    close(b.tip.absorbed, 0.5);
    assert!(a.tip.absorbed < 19. / 40. && b.tip.absorbed > 19. / 40.);
    close(far_speed(&[(a.tip, 0.5)]).unwrap(), 1. / 3.);
    close(far_speed(&[(b.tip, 0.5)]).unwrap(), 0.);
    assert!(far_speed(&[(a.tip, 0.5), (b.tip, 0.5)]).is_none());
}
#[test]
fn the_second_local_motion_can_discard_a_second_physical_root() {
    for mirror in [Mirror::TWIN, Mirror::BRAKE, Mirror::MOVING, Mirror::SOFT] {
        let mut t = Train::default();
        let mut readings = vec![];
        for intensity in [0.04, 0.08] {
            let e = Mirror {
                reflection: 0.5,
                ..mirror
            }
            .send(
                &mut t,
                Pulse {
                    intensity,
                    energy: 0.01,
                },
                SHARE,
            )
            .unwrap();
            assert_eq!(e.tip.candidates(0.5).len(), 2);
            readings.push((e.tip, 0.5));
        }
        assert!(far_speed(&readings[..1]).is_none());
        close(far_speed(&readings).unwrap(), mirror.span.drift);
    }
    assert!(sequence(Mirror::MOVING)[0].tip.candidates(1.).is_empty());
}
