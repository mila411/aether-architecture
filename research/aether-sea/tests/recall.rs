//! Independent incidence, beat and local clock checks. All start at rest.
use aether_sea::{
    continuity::local::{
        afterlight::recall::{Bench, Body, Clock, Material, Mount, Packet, Port, Status},
        Cell, Law, Medium,
    },
    Result,
};
use std::f64::consts::TAU;

fn balanced(i: usize, e: f64) -> Packet {
    Packet::new(i, [0.5 * e; 2]).unwrap()
}

#[test]
fn invalid_light_and_unresolved_clocks_are_rejected() {
    assert!(Packet::new(0, [1., -1.]).is_err());
    assert!(Packet::new(1, [f64::NAN, 0.]).is_err());
    assert!(Packet::new(2, [0., 0.]).is_err());
    assert!(Body::new(
        Material {
            loss: -1.,
            ..Material::default()
        },
        0.001
    )
    .is_err());
    assert!(Body::new(Material::default(), 0.5).is_err());
    assert!(instrument(
        0,
        Clock {
            threshold: 0.,
            ..Clock::default()
        }
    )
    .is_err());
    assert!(instrument(
        0,
        Clock {
            turns: 61.,
            ..Clock::default()
        }
    )
    .is_err());
}

#[test]
fn every_contact_and_emission_is_paid_for() -> Result {
    for port in [Port::Common, Port::Separate] {
        let mut source = Body::new(
            Material {
                turns: [3.5, 5.25],
                loss: 0.3,
                port,
                yield_energy: 0.,
                ..Material::default()
            },
            1. / 240.,
        )?;
        for i in 0..4000 {
            let p = if i % 3 == 0 {
                Packet::new(i % 2, [0.002 * (i % 7) as f64, 0.003 * (i % 11) as f64])?
            } else {
                Packet::default()
            };
            let before = source.energy();
            let x = source.step(p);
            assert!(x.rejected >= 0. && x.dissipated >= 0. && x.radiated >= 0.);
            let after = source.energy() + x.rejected + x.dissipated + x.radiated;
            assert!((before + p.energy() - after).abs() < 2e-14);
        }
    }
    Ok(())
}

#[test]
fn the_first_dark_flash_is_predicted_by_free_motion() -> Result {
    for rate in [240, 480, 960, 1920] {
        for df in [
            -0.5, -0.25, -0.125, -0.0625, 0., 0.03125, 0.0625, 0.125, 0.25, 0.5, 1.,
        ] {
            let m = Material {
                turns: [4., 4. + df],
                ..Material::default()
            };
            let mut a = Body::new(m, 1. / rate as f64)?;
            let weight = 0.5 * (1. - (-m.absorption).exp());
            let mut actual = None;
            let mut predicted = None;
            for k in 0..10 * rate {
                let p = if k == 0 {
                    balanced(0, 0.5)
                } else if k == rate / 8 {
                    balanced(1, 0.5)
                } else {
                    Packet::default()
                };
                let t = (k as f64 + 0.5) / rate as f64;
                let x = (TAU * 4. * t).sin();
                let y = if k >= rate / 8 {
                    (TAU * (4. + df) * (t - 0.125)).sin()
                } else {
                    0.
                };
                let projection = 0.5 * weight * (x + y).powi(2);
                let f = a.step(p);
                if projection > m.yield_energy {
                    predicted = Some(k);
                }
                if f.radiated > 0. {
                    actual = Some(k);
                }
                if actual.is_some() || predicted.is_some() {
                    break;
                }
                assert!((projection - f.projected).abs() < 4e-12);
            }
            assert_eq!(actual, predicted);
            assert_eq!(actual.is_some(), df != 0.);
            if let Some(k) = actual {
                let bound = (1. - m.yield_energy / weight).acos() / (TAU * df.abs());
                assert!((k as f64 + 0.5) / rate as f64 >= 0.125 + bound);
            }
        }
    }
    Ok(())
}

#[test]
fn individual_payments_and_separate_power_cannot_cross_the_yield() -> Result {
    for (port, e1, e2) in [
        (Port::Common, 1., 0.),
        (Port::Common, 0., 1.),
        (Port::Separate, 0.5, 0.5),
    ] {
        let mut a = Body::new(
            Material {
                turns: [4., 4.25],
                port,
                ..Material::default()
            },
            1. / 240.,
        )?;
        for k in 0..4800 {
            let p = match k {
                0 => balanced(0, e1),
                30 => balanced(1, e2),
                _ => Packet::default(),
            };
            let flow = a.step(p);
            assert!(flow.projected <= 0.5 + 1e-12);
            assert_eq!(flow.radiated, 0.);
        }
    }
    Ok(())
}

fn instrument(offset: usize, clock: Clock) -> Result<Bench> {
    let sea = Medium::new(
        Law {
            cells: 120,
            rate: 240,
            lag: 2,
            radius: 60,
            ..Law::default()
        },
        |_| Cell {
            activity: [0.5; 2],
            ..Cell::default()
        },
    )?;
    let mut guide = vec![Packet::default(); offset + 31];
    guide[offset] = balanced(0, 0.5);
    guide[offset + 30] = balanced(1, 0.5);
    Bench::new(
        sea,
        Mount {
            source: 100,
            eye: 20,
            unit: 0.05,
        },
        Material {
            turns: [4., 4.25],
            ..Material::default()
        },
        clock,
        guide,
    )
}

#[test]
fn no_future_packet_start_pulse_or_partial_tape() -> Result {
    let mut a = instrument(0, Clock::default())?;
    let mut b = instrument(137, Clock::default())?;
    for _ in 0..137 {
        let s = b.step()?;
        assert_eq!(s.source.incident + s.source.radiated + s.paid, 0.);
        assert_eq!(b.eye().status(), Status::Waiting);
    }
    let mut paid = 0.;
    let mut first = None;
    let mut started = false;
    for k in 1..=2100 {
        let before = a.eye().status();
        let s = a.step()?;
        let t = b.step()?;
        assert_eq!(s.source.radiated, t.source.radiated);
        if s.source.radiated > 0. {
            first.get_or_insert(k);
        }
        if s.paid > 0. {
            assert!(first.is_some_and(|j| k >= j + 39));
        }
        paid += s.paid;
        let eye = a.eye();
        if before == Status::Waiting {
            assert_eq!(eye.stored(), 0.);
            started |= eye.status() == Status::Recording;
        }
        if eye.sealed() < 8 {
            assert_eq!(eye.tape(), None);
        }
        assert!((paid - eye.stored() - eye.clock_energy() - eye.heat()).abs() < 1e-13);
        assert_eq!(eye.status(), b.eye().status());
    }
    assert!(started);
    let ta = a.eye().tape().unwrap();
    assert!(ta.iter().all(|v| *v > 0.));
    for (x, y) in ta.iter().zip(b.eye().tape().unwrap()) {
        assert!((x - y).abs() < 1e-13);
    }
    Ok(())
}

#[test]
fn clock_failure_cannot_change_the_source_or_invent_a_complete_tape() -> Result {
    let mut depleted = instrument(
        0,
        Clock {
            loss: 0.45,
            ..Clock::default()
        },
    )?;
    let mut blind = instrument(
        0,
        Clock {
            pilot: 0.,
            ..Clock::default()
        },
    )?;
    for _ in 0..2400 {
        let x = depleted.step()?;
        let y = blind.step()?;
        assert_eq!(x.source.radiated, y.source.radiated);
        assert_eq!(y.paid, 0.);
    }
    assert_eq!(depleted.eye().status(), Status::Spent);
    assert!((1..8).contains(&depleted.eye().sealed()));
    assert!(depleted.eye().tape().is_none());
    assert_eq!(blind.eye().status(), Status::Waiting);
    Ok(())
}

#[test]
fn any_positive_rounding_in_this_family_allows_an_early_leak() -> Result {
    for width in [0., 0.0001, 0.001, 0.01, 0.1, 1.] {
        let mut m = Body::new(
            Material {
                rounding: width,
                ..Material::default()
            },
            1. / 240.,
        )?;
        let f = m.step(balanced(0, 0.5));
        assert_eq!(f.radiated > 0., width > 0.);
        assert!(f.radiated <= f.projected);
        assert!((f.incident - m.energy() - f.radiated - f.rejected).abs() < 1e-14);
    }
    Ok(())
}

#[test]
fn opposite_contacts_can_leave_the_same_motion() -> Result {
    for rate in [240, 480, 960] {
        let mut a = Body::new(Material::default(), 1. / rate as f64)?;
        let mut b = a.clone();
        for i in 0..rate / 4 {
            let x = a.step(if i == 0 {
                Packet::new(0, [1., 0.])?
            } else {
                Packet::default()
            });
            let y = b.step(if i == rate / 16 {
                Packet::new(0, [0., 1.])?
            } else {
                Packet::default()
            });
            assert_eq!(x.radiated + y.radiated, 0.);
        }
        for (x, y) in a.modes().iter().zip(b.modes()) {
            assert!((x.velocity - y.velocity).abs() < 1e-13);
            assert!((x.displacement - y.displacement).abs() < 1e-13);
        }
    }
    Ok(())
}

fn chain(prefix: usize, delay: usize, turns: f64) -> Result<Bench> {
    use aether_sea::continuity::local::afterlight::recall::Lamp;
    let sea = Medium::new(Law::default(), |_| Cell {
        activity: [0.5; 2],
        ..Cell::default()
    })?;
    let mut old = vec![Packet::default(); prefix + 1];
    old[prefix] = balanced(0, 1.);
    let mut pair = vec![Packet::default(); prefix + 61];
    pair[prefix] = balanced(0, 0.5);
    pair[prefix + 60] = balanced(1, 0.5);
    Bench::new(
        sea,
        Mount {
            source: 200,
            eye: 40,
            unit: 0.05,
        },
        Material {
            turns: [turns; 2],
            ..Material::default()
        },
        Clock::default(),
        old,
    )?
    .with_lamp(Lamp {
        material: Material {
            turns: [2., 2.125],
            ..Material::default()
        },
        initial: pair,
        length: delay,
        transmission: 1. / 6.,
    })
}

#[test]
fn a_live_guide_obeys_causality_and_the_whole_optical_balance() -> Result {
    assert!(chain(60, 0, 4.).is_err());
    for (delay, f, shine) in [
        (30, 4., true),
        (60, 4., false),
        (30, 4.125, false),
        (60, 4.125, true),
    ] {
        let mut rig = chain(60, delay, f)?;
        let mut losses = 0.;
        let mut first = None;
        let mut hit = None;
        let mut from_a = 0.;
        let mut delivered = 0.;
        for k in 1..=2400 {
            let event = rig.step()?;
            let c = event.link.unwrap();
            if c.upstream.radiated > 0. {
                first.get_or_insert(k);
            }
            if c.arrived > 0. {
                hit.get_or_insert(k);
            }
            if event.source.radiated > 0. {
                assert!(hit.is_some());
            }
            from_a += event.source.radiated;
            delivered += c.arrived;
            losses += event.source.dissipated
                + event.source.rejected
                + c.upstream.dissipated
                + c.upstream.rejected
                + c.escaped;
            let eye = rig.eye();
            let total = 0.05 * (rig.body().energy() + rig.upstream().unwrap().energy() + losses)
                + rig.in_flight()
                + rig.sea().budget().light
                + eye.stored()
                + eye.heat()
                + eye.clock_energy();
            assert!((total - 0.1).abs() < 1e-11);
        }
        assert_eq!(first, Some(641));
        assert_eq!(hit, Some(641 + delay));
        assert_eq!(from_a > delivered, shine);
        assert_eq!(rig.eye().tape().is_some(), shine);
        assert!((delivered - 0.07571894841).abs() < 1e-10);
    }
    Ok(())
}

#[test]
fn an_unfinished_exposure_can_finish_after_the_laboratory_stops() -> Result {
    let mut a = chain(60, 60, 4.125)?;
    let mut late = chain(240, 60, 4.125)?;
    for _ in 0..2400 {
        a.step()?;
        late.step()?;
    }
    assert_eq!(late.eye().sealed(), 7);
    assert!(late.eye().tape().is_none());
    let mut copy = late.clone();
    for _ in 0..180 {
        late.step()?;
        copy.step()?;
    }
    assert_eq!(copy.eye().tape(), late.eye().tape());
    for (v, w) in a
        .eye()
        .tape()
        .unwrap()
        .into_iter()
        .zip(late.eye().tape().unwrap())
    {
        assert!((v - w).abs() < 1e-13);
    }
    Ok(())
}
