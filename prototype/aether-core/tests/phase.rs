//! A passive station neither sustains nor extinguishes an optical path.
use aether_core::{
    spatial::{BondExchange, Dissipation, ElasticSheet, Material, PhaseTransition},
    AetherConfig, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
type Space = SpatialAether<3>;

fn medium() -> Result<Space> {
    let s = ElasticSheet::uniform(7, 4, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation {
            specific_heat: 0.1,
            ..Dissipation::viscous(0.08)
        })?
        .with_bond_exchange(BondExchange {
            mechanical: 0.1,
            optical: 0.8,
            cohesion: 0.0003,
            rate: 1. / 120.,
            activation: 5.,
        })?
        .with_phase_transition(PhaseTransition {
            quartic: 0.0003,
            mixing: 0.,
            entropy: 0.0025,
            reference_temperature: 1.08,
            interface: 0.00015,
            mobility: 400.,
        })?;
    Ok(Space::simulated(
        s,
        AetherConfig::default(),
        0.005,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )?
    .with_material_attenuation())
}

#[test]
fn dropping_an_observer_cannot_steer_the_wave() -> Result {
    let mut open = medium()?;
    let mut stop = medium()?;
    let mut incumbent = open.station([1., 1.], "task.*")?;
    let mut dropped = Some(stop.station([1., 1.], "task.*")?);
    for job in 0..2 {
        let wave = Wave::builder(format!("task.job{job}"))
            .timestamp(open.now())
            .payload(json!({"id":job}))
            .build();
        let id = *wave.id();
        let band = wave.channel().clone();
        let mut peers = Vec::new();
        for m in [&mut open, &mut stop] {
            assert!(m.emit_velocity_profile(wave.clone(), |[x, _]| if x == 1 {
                25.
            } else {
                0.
            })?);
            peers.push(
                m.station([4., 1.], band.clone())?
                    .with_exposure_threshold(0.01)?,
            );
        }
        let mut hits = [None; 2];
        for _ in 0..80 {
            open.advance()?;
            stop.advance()?;
            incumbent.try_recv(&open)?;
            if let Some(reader) = &mut dropped {
                reader.try_recv(&stop)?;
            }
            assert_eq!(open.sheet().balance(), stop.sheet().balance());
            assert!(open.sheet().phase_cells().eq(stop.sheet().phase_cells()));
            for (i, m) in [&open, &stop].into_iter().enumerate() {
                if let Some(r) = peers[i].try_recv(m)? {
                    assert_eq!(*r.wave.id(), id);
                    assert_eq!(r.wave.payload(), &json!({"id":job}));
                    assert!(hits[i].replace(r.tick).is_none());
                }
            }
        }
        assert!(hits[0].is_some());
        assert_eq!(hits[0], hits[1]);
        assert_eq!(
            peers[0].exposure(&open, &band, None),
            peers[1].exposure(&stop, &band, None)
        );
        dropped = None;
    }
    assert!(stop.sheet().balance().generated.phase > 0.);
    assert_eq!(open.rank(), 2);
    assert_eq!(stop.rank(), 2);
    Ok(())
}

#[test]
fn heat_and_structure_neither_consume_a_band_nor_replay_a_payload() -> Result {
    let mut m = medium()?;
    assert_eq!(m.level_bound(), 0.);
    let mut sensor = m.station([2., 1.], "task.*")?;
    m.deposit_heat(|_, n| 0.2 * n.capacity)?;
    assert!(m.level_bound() > 0.);
    for _ in 0..80 {
        m.advance()?;
        assert!(sensor.try_recv(&m)?.is_none());
        assert_eq!(m.rank(), 0);
    }
    assert!(m.sheet().balance().phase_entropy > 0.);
    assert_eq!(m.sheet().balance().optical, 0.);
    let wave = Wave::builder("task.test")
        .timestamp(m.now())
        .payload(json!({}))
        .build();
    assert!(m.emit_velocity_profile(wave, |_| 1.)?);
    assert!(sensor.try_recv(&m)?.is_some());
    let before = m.sheet().balance();
    assert!(m.absorb()? > 0.);
    let after = m.sheet().balance();
    assert_eq!(after.phase_storage, before.phase_storage);
    assert_eq!(after.phase_entropy, before.phase_entropy);
    assert_eq!(m.rank(), 0);
    assert!(sensor.try_recv(&m)?.is_none());
    Ok(())
}
