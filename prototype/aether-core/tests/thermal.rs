//! The protocol clock and the dissipative solver can expire different things.
use aether_core::{
    spatial::{
        Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback, ThermalFluctuations, Wind,
    },
    AetherConfig, AetherError, Channel, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

const SOURCE: [f64; 2] = [3., 3.];
const PROBE: [f64; 2] = [6., 3.];

fn losses() -> Dissipation {
    Dissipation {
        shear_viscosity: 0.48,
        bulk_viscosity: 0.336,
        optical_viscosity: 0.1,
        optical_relaxation_time: 0.,
        absorption_rate: 0.45,
        specific_heat: 1.3,
        conductivity: 0.23,
    }
}

fn space(p: Dissipation, max_age_ms: u64) -> SpatialAether<1> {
    SpatialAether::simulated(
        ElasticSheet::uniform(9, 7, Material::REFERENCE, 0.08)
            .unwrap()
            .with_dissipation(p)
            .unwrap(),
        AetherConfig {
            // A policy-attenuated signal could never reach a station.
            attenuation_factor: 0.,
            decay_time_ms: 1,
            max_age_ms,
            max_propagation: 1,
            allowed_sources: vec!["sensor".into()],
            ..Default::default()
        },
        0.65,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )
    .unwrap()
}

fn pulse(s: &SpatialAether<1>, value: u32) -> Wave {
    Wave::builder("room.load")
        .source("sensor")
        .timestamp(s.now())
        .payload(json!(value))
        .build()
}

#[test]
fn material_controls_loss_while_policy_still_limits_age_hops_and_source() {
    let mut ordinary = space(losses(), 10000);
    assert!(!ordinary.emit_at(SOURCE, pulse(&ordinary, 22)).unwrap());
    let mut live = space(losses(), 10000).with_material_attenuation();
    let mut expired = space(losses(), 400).with_material_attenuation();
    let forbidden = Wave::builder("room.load")
        .timestamp(live.now())
        .source("other")
        .build();
    assert!(matches!(
        live.emit_at(SOURCE, forbidden),
        Err(AetherError::AuthorizationFailed(_))
    ));
    let msg = pulse(&live, 22);
    for s in [&mut live, &mut expired] {
        assert!(s.emit_at(SOURCE, msg.clone()).unwrap());
        for _ in 0..20 {
            s.advance().unwrap();
        }
    }
    assert_eq!(live.sheet().balance(), expired.sheet().balance());
    let read = live
        .station(PROBE, "room.*")
        .unwrap()
        .try_recv(&live)
        .unwrap()
        .unwrap();
    assert_eq!(read.wave.id(), msg.id());
    assert_eq!(read.wave.amplitude().value(), read.level);
    assert!(read.temperature_rise > 0.);
    assert!(!live.emit_at(SOURCE, read.wave).unwrap());
    assert!(expired
        .station(PROBE, "room.*")
        .unwrap()
        .try_recv(&expired)
        .unwrap()
        .is_none());
    assert!(expired.level_at(PROBE, msg.channel(), None).unwrap() > 0.01);
}

#[test]
fn a_zero_crossing_does_not_release_a_slot_but_a_quiet_sheet_can_be_reused() {
    let mut air = space(losses(), 300000).with_material_attenuation();
    let mut rx = air.station(PROBE, "*").unwrap();
    assert_eq!(air.reclaim_if_quiet().unwrap(), None);
    assert!(air.emit_at(SOURCE, pulse(&air, 22)).unwrap());
    let band = Channel::new("room.load");
    assert_eq!(air.level_at(PROBE, &band, None), Some(0.));
    assert_eq!(air.reclaim_if_quiet().unwrap(), None);
    assert!(matches!(
        air.emit_at(SOURCE, pulse(&air, 23)),
        Err(AetherError::CapacityExceeded)
    ));
    let mut first = None;
    let mut last = None;
    let mut released = None;
    for i in 1..=600 {
        air.advance().unwrap();
        let level = air.level_at(PROBE, &band, None).unwrap();
        assert!(level <= air.level_bound());
        if level > 0.01 {
            last = Some(i);
            if first.is_none() {
                first = Some(i);
                assert_eq!(
                    rx.try_recv(&air).unwrap().unwrap().wave.payload(),
                    &json!(22)
                );
            }
        }
        let b = air.sheet().balance();
        if let Some(extracted) = air.reclaim_if_quiet().unwrap() {
            assert_eq!(extracted, b.optical);
            assert!(extracted < 1e-8);
            assert_eq!(air.sheet().balance().thermal, b.thermal);
            assert!(b.thermal > 0.8 && b.kinetic + b.strain > 0.);
            released = Some(i);
            break;
        }
    }
    assert!(first.unwrap() < last.unwrap() && last.unwrap() < released.unwrap());
    assert_eq!(air.rank(), 0);
    assert!(air.emit_at(SOURCE, pulse(&air, 23)).unwrap());
    for _ in 0..20 {
        air.advance().unwrap();
    }
    assert_eq!(
        rx.try_recv(&air).unwrap().unwrap().wave.payload(),
        &json!(23)
    );
}

#[test]
fn drifting_motion_does_not_extend_the_bound_but_undamped_strain_can() {
    let mut drifting = space(losses(), 300000).with_material_attenuation();
    let mut still = space(losses(), 300000).with_material_attenuation();
    let mut ringing = space(
        Dissipation {
            shear_viscosity: 0.,
            bulk_viscosity: 0.,
            ..losses()
        },
        300000,
    )
    .with_material_attenuation();
    let msg = pulse(&still, 22);
    for s in [&mut still, &mut drifting, &mut ringing] {
        assert!(s.emit_at(SOURCE, msg.clone()).unwrap());
    }
    drifting.boost(Wind::new(0.1, -0.08).unwrap()).unwrap();
    for _ in 0..500 {
        for s in [&mut still, &mut drifting, &mut ringing] {
            s.advance().unwrap();
        }
        assert!((still.level_bound() - drifting.level_bound()).abs() < 1e-12);
    }
    assert!(still.level_bound() < 0.01);
    assert!(drifting.sheet().balance().kinetic > 0.1);
    assert!(drifting.reclaim_if_quiet().unwrap().is_some());
    assert!(ringing.sheet().balance().optical < 1e-9);
    assert!(ringing.reclaim_if_quiet().unwrap().is_none());
}

#[test]
fn joining_during_a_dark_interval_can_still_catch_a_returning_pulse() {
    let mut air = space(losses(), 300000).with_material_attenuation();
    let msg = pulse(&air, 42);
    let id = *msg.id();
    assert!(air.emit_at(SOURCE, msg).unwrap());
    let mut early = air.station(PROBE, "room.*").unwrap();
    let mut first = None;
    for _ in 0..38 {
        air.advance().unwrap();
        if let Some(r) = early.try_recv(&air).unwrap() {
            assert!(first.replace(r.tick).is_none());
            assert_eq!(r.wave.id(), &id);
        }
    }
    assert!(first.is_some());
    // t = 3.04 lies between the first and second visibility intervals.
    let mut joined = air.station(PROBE, "room.*").unwrap();
    assert!(joined.try_recv(&air).unwrap().is_none());
    assert!(air.reclaim_if_quiet().unwrap().is_none());
    for _ in 0..20 {
        air.advance().unwrap();
        assert!(early.try_recv(&air).unwrap().is_none());
        if let Some(r) = joined.try_recv(&air).unwrap() {
            assert_eq!(r.wave.id(), &id);
            assert!(r.tick > 38 && r.temperature_rise > 0.);
            return;
        }
    }
    panic!("missed the second interval");
}

#[test]
fn velocity_profiles_carry_decodable_frames_and_share_heat_between_distinct_bands() {
    let law = ThermalFeedback {
        expansion: 0.05,
        modulus_slope: 0.9,
        viscosity_slope: 1.2,
    };
    let sheet = ElasticSheet::<2>::uniform(7, 7, Material::REFERENCE, 0.05)
        .unwrap()
        .with_dissipation(losses())
        .unwrap()
        .with_thermal_feedback(law)
        .unwrap();
    let mut air = SpatialAether::simulated(
        sheet,
        AetherConfig::default(),
        0.25,
        DateTime::UNIX_EPOCH,
        TimeDelta::milliseconds(50),
    )
    .unwrap()
    .with_material_attenuation();
    let task = Wave::builder("room.task")
        .timestamp(air.now())
        .payload(json!(42))
        .build();
    let load = Wave::builder("room.task")
        .interference_key("local")
        .timestamp(air.now())
        .build();
    let band = task.channel().clone();
    let cold = air.sheet().balance();
    for bad in [0., f64::NAN] {
        assert!(air.emit_velocity_profile(load.clone(), |_| bad).is_err());
        assert_eq!(air.rank(), 0);
        assert_eq!(air.sheet().balance(), cold);
    }
    let shape = |node: [usize; 2]| if node == [3, 3] { 1. } else { 0. };
    assert!(air.emit_velocity_profile(load, shape).unwrap());
    let expected = 0.25_f64.powi(2) * losses().absorption_rate;
    let power = air.absorption_power(3, 3, &band, Some("local")).unwrap();
    assert!((power - expected).abs() < 1e-13);
    assert_eq!(air.absorption_power(3, 3, &band, None), Some(0.));
    assert_eq!(air.absorption_power(7, 0, &band, None), None);
    for _ in 0..10 {
        air.advance().unwrap();
    }
    let local = air.sheet().at(SOURCE).unwrap();
    let before = air.sheet().balance();
    assert!(air.emit_velocity_profile(task.clone(), shape).unwrap());
    let after = air.sheet().balance();
    assert!((after.energy() - before.energy() - 0.5 * 0.25_f64.powi(2)).abs() < 1e-13);
    assert!((air.absorption_power(3, 3, &band, None).unwrap() - expected).abs() < 1e-13);
    assert_eq!(air.rank(), 2);
    let mut station = air.station(SOURCE, band.clone()).unwrap();
    let read = std::iter::from_fn(|| station.try_recv(&air).unwrap())
        .find(|r| r.wave.id() == task.id())
        .unwrap();
    assert_eq!(read.wave.payload(), &json!(42));
    assert_eq!(read.temperature_rise, local.temperature_rise);
    assert_eq!(
        read.element_temperature_rise,
        local.element_temperature_rise
    );
    assert_eq!(read.material, local.material);
    assert_eq!(read.dissipation, local.dissipation);
    assert!(read.material.shear_modulus() > 1.);
    assert!(read.dissipation.shear_viscosity > losses().shear_viscosity);
    assert!(air.reclaim_if_quiet().unwrap().is_none());
    let extracted = air.absorb().unwrap();
    assert_eq!(air.rank(), 0);
    assert_eq!(air.absorption_power(3, 3, &band, None), Some(0.));
    assert!(station.try_recv(&air).unwrap().is_none());
    let b = air.sheet().balance();
    assert_eq!(b.generated, after.generated);
    assert!((after.energy() - b.energy() - extracted).abs() < 1e-13);
    assert!(b.thermal > 0.);
}

#[test]
fn cooling_can_release_a_signal_slot_after_the_last_transmission() {
    let medium = |surface| {
        let sheet = ElasticSheet::<1>::uniform(4, 4, Material::REFERENCE, 0.08)
            .unwrap()
            .with_dissipation(losses())
            .unwrap()
            .with_thermal_feedback(ThermalFeedback {
                expansion: 0.05,
                modulus_slope: 0.6,
                viscosity_slope: 1.,
            })
            .unwrap()
            .with_heat_bath(HeatBath {
                surface,
                ..Default::default()
            })
            .unwrap();
        SpatialAether::simulated(
            sheet,
            AetherConfig::default(),
            0.3,
            DateTime::UNIX_EPOCH,
            TimeDelta::milliseconds(80),
        )
        .unwrap()
        .with_material_attenuation()
    };
    let mut open = medium(0.32);
    let mut closed = medium(0.);
    let mut rx = open.station([1.5, 1.5], "room.load").unwrap();
    let one = pulse(&open, 1);
    for space in [&mut open, &mut closed] {
        assert!(space.emit_velocity_profile(one.clone(), |_| 1.).unwrap());
        assert!(space.reclaim_if_quiet().unwrap().is_none());
    }
    assert_eq!(rx.try_recv(&open).unwrap().unwrap().wave.id(), one.id());
    for _ in 0..600 {
        open.advance().unwrap();
        closed.advance().unwrap();
    }
    assert!(open.sheet().balance().optical < 1e-12 && closed.sheet().balance().optical < 1e-12);
    assert_eq!(closed.sheet().balance().exchange.net(), 0.);
    assert!(open.sheet().balance().exchange.net() > 0.4);
    assert!(closed.reclaim_if_quiet().unwrap().is_none());
    // The thermal state can change the bound, but cannot reclaim a
    // direction by itself. The application still initiates extraction.
    assert_eq!(open.rank(), 1);
    let before = open.sheet().balance();
    let removed = open.reclaim_if_quiet().unwrap().unwrap();
    let after = open.sheet().balance();
    assert_eq!(before.exchange, after.exchange);
    assert!((before.accounted_energy() - after.accounted_energy() - removed).abs() < 1e-13);
    assert_eq!(open.rank(), 0);
    let two = pulse(&open, 2);
    assert!(open.emit_velocity_profile(two.clone(), |_| 1.).unwrap());
    let read = rx.try_recv(&open).unwrap().unwrap();
    assert_eq!(read.wave.id(), two.id());
    assert_eq!(read.wave.payload(), &json!(2));
}

#[test]
fn fluctuating_stress_preserves_dark_channels_frames_and_explicit_extraction() {
    let sheet = ElasticSheet::<1>::uniform(9, 7, Material::REFERENCE, 0.08)
        .unwrap()
        .with_dissipation(losses())
        .unwrap()
        .with_thermal_feedback(ThermalFeedback {
            expansion: 0.04,
            modulus_slope: 0.8,
            viscosity_slope: 1.2,
        })
        .unwrap()
        .with_heat_bath(HeatBath {
            surface: 0.2,
            ..Default::default()
        })
        .unwrap()
        .with_thermal_fluctuations(ThermalFluctuations {
            boltzmann: 1e-5,
            seed: 8,
        })
        .unwrap();
    let mut air = SpatialAether::simulated(
        sheet,
        AetherConfig::default(),
        0.3,
        DateTime::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )
    .unwrap()
    .with_material_attenuation();
    let band = Channel::new("room.load");
    let mut early = air.station(PROBE, "room.*").unwrap();
    for _ in 0..32 {
        air.advance().unwrap();
        assert!(early.try_recv(&air).unwrap().is_none());
        assert_eq!(air.level_at(PROBE, &band, None), Some(0.));
    }
    assert_eq!(air.rank(), 0);
    assert!(air.sheet().balance().kinetic > 0.);
    let msg = pulse(&air, 73);
    assert!(air.emit_at(SOURCE, msg.clone()).unwrap());
    for _ in 0..10 {
        air.advance().unwrap();
    }
    let mut late = air.station(PROBE, "room.*").unwrap();
    let mut seen = [false; 2];
    for _ in 0..64 {
        air.advance().unwrap();
        for (heard, rx) in seen.iter_mut().zip([&mut early, &mut late]) {
            if let Some(read) = rx.try_recv(&air).unwrap() {
                assert!(!*heard);
                assert_eq!(read.wave.id(), msg.id());
                assert_eq!(read.wave.payload(), &json!(73));
                *heard = true;
            }
        }
    }
    assert_eq!(seen, [true, true]);
    assert!(air.level_bound().is_infinite());
    assert_eq!(air.reclaim_if_quiet().unwrap(), None);
    assert_eq!(air.rank(), 1);
    let before = air.sheet().balance();
    let extracted = air.absorb().unwrap();
    let after = air.sheet().balance();
    assert_eq!(before.fluctuations, after.fluctuations);
    assert!((before.energy() - after.energy() - extracted).abs() < 1e-13);
    assert_eq!(air.rank(), 0);
    for _ in 0..12 {
        air.advance().unwrap();
    }
    assert_eq!(air.sheet().balance().optical, 0.);
    assert!(late.try_recv(&air).unwrap().is_none());
    let next = pulse(&air, 74);
    assert!(air.emit_velocity_profile(next.clone(), |_| 1.).unwrap());
    assert_eq!(late.try_recv(&air).unwrap().unwrap().wave.id(), next.id());
}
