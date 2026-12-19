//! A local integrating receiver in an analytically uniform velocity field.
use aether_core::{
    spatial::{Annealing, BondExchange, Dissipation, ElasticSheet, Material, Viscoplasticity},
    AetherConfig, Channel, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn medium(lifetime: u64) -> Result<SpatialAether<4>> {
    let s = ElasticSheet::uniform(5, 4, Material::REFERENCE, 0.1)?
        .with_dissipation(Dissipation::default())?
        .with_viscoplasticity(Viscoplasticity::maxwell(1.))?
        .with_annealing(Annealing {
            shear_memory: 0.05,
            activation: 4.,
            ..Default::default()
        })?
        .with_bond_exchange(BondExchange {
            mechanical: 0.1,
            optical: 0.6,
            cohesion: 0.001,
            rate: 0.05,
            activation: 4.,
        })?;
    Ok(SpatialAether::simulated(
        s,
        AetherConfig {
            max_age_ms: lifetime,
            ..Default::default()
        },
        0.005,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(100),
    )?
    .with_material_attenuation())
}

fn send(s: &mut SpatialAether<4>, key: &str, gain: f64) -> Result<()> {
    let wave = Wave::builder("work.new")
        .timestamp(s.now())
        .payload(json!({"key":key}))
        .interference_key(key)
        .build();
    assert!(s.emit_velocity_profile(wave, |_| gain)?);
    Ok(())
}

#[test]
fn exposures_follow_only_observed_ticks_in_the_current_epoch() -> Result {
    let mut s = medium(5000)?;
    let ch = Channel::new("work.new");
    for bad in [-1., f64::NAN, f64::INFINITY] {
        assert!(s
            .station([2., 2.], "work.*")?
            .with_exposure_threshold(bad)
            .is_err());
    }
    send(&mut s, "a", 1.)?;
    for _ in 0..3 {
        s.advance()?;
    }
    let mut late = s
        .station([2., 2.], "work.*")?
        .with_exposure_threshold(0.15)?;
    assert_eq!(late.exposure(&s, &ch, Some("a")), None);
    assert!(late.try_recv(&s)?.is_none());
    assert_eq!(late.exposure(&s, &ch, Some("a")), Some(0.));
    s.advance()?;
    assert!(late.try_recv(&s)?.is_none());
    assert!(late.try_recv(&s)?.is_none());
    assert!((late.exposure(&s, &ch, Some("a")).unwrap() - 0.1).abs() < 1e-13);
    s.advance()?;
    s.advance()?;
    assert!(late.try_recv(&s)?.is_none());
    let tick = s.sheet().tick();
    let rank = s.rank();
    let before = s.now();
    let heat = s.deposit_heat(|_, p| 0.1 * p.capacity)?;
    assert!((heat - 1.2).abs() < 1e-13);
    assert_eq!((s.sheet().tick(), s.rank(), s.now()), (tick, rank, before));
    assert!(s.deposit_heat(|_, _| -1.).is_err());
    assert!(late.try_recv(&s)?.is_none());
    s.advance()?;
    assert_eq!(
        late.try_recv(&s)?.unwrap().wave.payload(),
        &json!({"key":"a"})
    );
    assert!(late.try_recv(&s)?.is_none());
    assert!((late.exposure(&s, &ch, Some("a")).unwrap() - 0.2).abs() < 1e-13);
    let foreign = medium(5000)?;
    assert_eq!(late.exposure(&foreign, &ch, Some("a")), None);
    assert!(late.try_recv(&foreign).is_err());
    s.absorb()?;
    assert_eq!(late.exposure(&s, &ch, Some("a")), None);
    send(&mut s, "a", 1.)?;
    assert!(late.try_recv(&s)?.is_none());
    assert_eq!(late.exposure(&s, &ch, Some("a")), Some(0.));
    Ok(())
}

#[test]
fn independent_bands_are_sampled_even_when_the_first_decodes() -> Result {
    let mut s = medium(5000)?;
    let ch = Channel::new("work.new");
    send(&mut s, "a", 1.)?;
    send(&mut s, "b", 0.5)?;
    let mut point = s
        .station([2., 2.], "work.*")?
        .with_exposure_threshold(0.14)?;
    let mut instant = s.station([2., 2.], "work.*")?;
    assert!(instant.try_recv(&s)?.is_some());
    assert_eq!(instant.exposure(&s, &ch, Some("a")), None);
    for k in 0..=7 {
        if k > 0 {
            s.advance()?;
        }
        let hit = point.try_recv(&s)?;
        let key = hit.as_ref().and_then(|r| r.wave.interference_key());
        assert_eq!(
            key,
            match k {
                2 => Some("a"),
                6 => Some("b"),
                _ => None,
            }
        );
        for (name, rate) in [("a", 1.), ("b", 0.5)] {
            let dose = point.exposure(&s, &ch, Some(name)).unwrap();
            assert!((dose - 0.1 * (k as f64) * rate * rate).abs() < 1e-13);
        }
    }
    Ok(())
}

#[test]
fn an_open_gate_cannot_replay_an_expired_or_too_weak_message() -> Result {
    for (lifetime, floor) in [(150, 0.), (5000, 1.5)] {
        let mut s = medium(lifetime)?;
        send(&mut s, "a", 1.)?;
        let mut point = s
            .station([2., 2.], "work.*")?
            .with_threshold(floor)?
            .with_exposure_threshold(0.15)?;
        for _ in 0..5 {
            assert!(point.try_recv(&s)?.is_none());
            s.advance()?;
        }
        assert!(
            point
                .exposure(&s, &Channel::new("work.new"), Some("a"))
                .unwrap()
                > 0.35
        );
    }
    Ok(())
}
