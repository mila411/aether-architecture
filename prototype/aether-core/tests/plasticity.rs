//! A quiet optical field, residual mechanical energy, and one message slot.
use aether_core::{
    spatial::{Dissipation, ElasticSheet, HeatBath, Material, ThermalFeedback, Viscoplasticity},
    AetherConfig, AetherError, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[test]
fn a_cold_sheet_can_keep_a_slot_without_replaying_the_old_frame() -> Result<()> {
    const GAIN: f64 = 0.005;
    for onset in [None, Some(0.), Some(0.001)] {
        let mut sheet = ElasticSheet::<1>::uniform(6, 5, Material::REFERENCE, 0.1)?
            .with_dissipation(Dissipation {
                shear_viscosity: 0.5,
                bulk_viscosity: 0.5,
                optical_viscosity: 0.18,
                absorption_rate: 0.35,
                conductivity: 0.05,
                ..Default::default()
            })?
            .with_heat_bath(HeatBath {
                surface: 0.3,
                ..Default::default()
            })?
            .with_thermal_feedback(ThermalFeedback {
                expansion: 0.1,
                modulus_slope: 0.9,
                viscosity_slope: 0.8,
            })?
            .with_two_stage_integrator()?;
        if let Some(yield_strain) = onset {
            sheet = sheet.with_viscoplasticity(Viscoplasticity {
                yield_strain,
                ..Viscoplasticity::maxwell(1.1)
            })?;
        }
        let mut air = SpatialAether::simulated(
            sheet,
            AetherConfig::default(),
            GAIN,
            DateTime::<Utc>::UNIX_EPOCH,
            TimeDelta::milliseconds(100),
        )?
        .with_material_attenuation();
        let old = Wave::builder("job.first")
            .timestamp(air.now())
            .payload(json!(1))
            .build();
        assert!(air.emit_velocity_profile(old, |p| if p == [2, 2] {
            0.4_f64.sqrt() / GAIN
        } else {
            0.
        })?);
        assert!((air.sheet().balance().energy() - 0.2).abs() < 1e-12);
        for _ in 0..1600 {
            air.advance()?;
        }
        let balance = air.sheet().balance();
        let shape = air.sheet().deformation_elements().collect::<Vec<_>>();
        assert_eq!(air.rank(), 1);
        assert!(balance.optical < 1e-18 && balance.kinetic < 1e-12);
        let mut station = air.station([3., 2.], "job.*")?;
        assert!(station.try_recv(&air)?.is_none());
        let next = Wave::builder("job.next")
            .timestamp(air.now())
            .payload(json!(2))
            .build();
        let bound = air.level_bound();
        let reclaimed = air.reclaim_if_quiet()?;
        println!(
            "yield={onset:?} optical={} strain={} level_bound={bound} reclaimed={reclaimed:?}",
            balance.optical, balance.strain
        );
        if onset == Some(0.001) {
            assert!(reclaimed.is_none() && bound > 0.1);
            assert!(matches!(
                air.emit_at([2., 2.], next.clone()),
                Err(AetherError::CapacityExceeded)
            ));
            assert!(air.absorb()?.abs() < 1e-16);
        } else {
            assert!(reclaimed.is_some() && bound < 0.01);
        }
        assert_eq!(air.rank(), 0);
        assert_eq!(
            air.sheet().deformation_elements().collect::<Vec<_>>(),
            shape
        );
        assert_eq!(air.sheet().balance().strain, balance.strain);
        let id = *next.id();
        assert!(air.emit_at([2., 2.], next)?);
        for _ in 0..20 {
            air.advance()?;
            if let Some(read) = station.try_recv(&air)? {
                assert_eq!(*read.wave.id(), id);
                assert_eq!(read.wave.payload(), &json!(2));
                break;
            }
            assert!(air.sheet().tick() < 1620, "new request never arrived");
        }
    }
    Ok(())
}

// A relaxing transverse spring can leave a static displacement gradient.
// The station only couples to velocity. A silent field need not be zero.
#[test]
fn a_station_cannot_read_a_static_offset_even_before_message_expiry() -> Result<()> {
    let s = ElasticSheet::<1>::uniform(5, 4, Material::REFERENCE, 0.1)?
        .with_dissipation(Dissipation {
            absorption_rate: 0.4,
            conductivity: 0.08,
            ..Dissipation::viscous(0.31)
        })?
        .with_heat_bath(HeatBath {
            surface: 0.25,
            ..Default::default()
        })?
        .with_viscoplasticity(Viscoplasticity::maxwell(1.))?
        .with_transverse_flow(0.5)?
        .with_two_stage_integrator()?;
    let mut air = SpatialAether::simulated(
        s,
        AetherConfig::default(),
        0.005,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(100),
    )?
    .with_material_attenuation();
    let wave = Wave::builder("job.static")
        .timestamp(air.now())
        .payload(json!(42))
        .build();
    let mut early = air.station([1., 1.], "job.static")?;
    assert!(air.emit_velocity_profile(wave, |p| match p {
        [1, 1] => 40.,
        [3, 1] => -40.,
        _ => 0.,
    })?);
    assert!(early.try_recv(&air)?.is_some());
    for _ in 0..1400 {
        air.advance()?;
    }
    let offset = |a: &SpatialAether<1>| {
        a.sheet().at([1., 1.]).unwrap().light[0] - a.sheet().at([3., 1.]).unwrap().light[0]
    };
    let mut late = air.station([1., 1.], "job.static")?;
    println!(
        "offset={} optical={} bound={}",
        offset(&air),
        air.sheet().balance().optical,
        air.level_bound()
    );
    assert!(offset(&air).abs() > 0.01);
    assert!(air.level_bound() < AetherConfig::default().min_amplitude);
    assert!(late.try_recv(&air)?.is_none());
    let shape = air.sheet().deformation_elements().collect::<Vec<_>>();
    assert!(shape.iter().any(|e| e.rest_shear > 1e-5));
    assert!(air.reclaim_if_quiet()?.is_some());
    assert_eq!(offset(&air), 0.);
    assert_eq!(
        shape,
        air.sheet().deformation_elements().collect::<Vec<_>>()
    );
    Ok(())
}
