//! Physical matter and software observers have different lifetimes.
use aether_core::{
    spatial::{Dissipation, ElasticSheet, EmbeddedBody, Material, Wind},
    AetherConfig, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

type Space = SpatialAether<3>;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const SITE: [usize; 2] = [3, 2];

fn medium() -> Result<Space> {
    receiver(1.5)
}

fn receiver(absorption: f64) -> Result<Space> {
    let sheet = ElasticSheet::uniform(7, 5, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::default())?
        .with_body(
            SITE,
            EmbeddedBody {
                mass: 1.,
                capacity: 0.2,
                absorption,
                conductance: 0.1,
            },
            |p| if p == SITE { 1. } else { 0. },
        )?;
    Ok(Space::simulated(
        sheet,
        AetherConfig::default(),
        0.1,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )?
    .with_material_attenuation())
}

fn emit(space: &mut Space, name: &str, gain: f64) -> Result<Wave> {
    let wave = Wave::builder(name)
        .timestamp(space.now())
        .payload(json!({"gain":gain}))
        .build();
    assert!(space.emit_velocity_profile(wave.clone(), |p| if p == SITE { gain } else { 0. })?);
    Ok(wave)
}

#[test]
fn independent_readers_share_one_absorber_and_count_only_their_own_band() -> Result {
    let mut m = medium()?;
    let target = emit(&mut m, "job.new", 1.)?;
    let other = emit(&mut m, "job.old", 3.)?;
    let mut copy = m.fork_simulation()?;
    let mut a = m
        .body_station(SITE, "job.new")?
        .with_absorbed_energy_threshold(0.001)?;
    let mut b = m
        .body_station(SITE, "job.new")?
        .with_absorbed_energy_threshold(0.001)?;
    assert!(a.try_recv(&copy).is_err());
    assert!(a.try_recv(&m)?.is_none() && b.try_recv(&m)?.is_none());
    let mut sum = 0.;
    let mut count = 0;
    for _ in 0..20 {
        m.advance()?;
        copy.advance()?;
        let last = m.body_absorbed(SITE, target.channel(), None).unwrap();
        let hot = m.body_absorbed(SITE, other.channel(), None).unwrap();
        assert!((hot - 9. * last).abs() < 1e-14);
        sum += last;
        let first = a.try_recv(&m)?;
        let second = b.try_recv(&m)?;
        assert_eq!(first.is_some(), second.is_some());
        if let Some(read) = first {
            assert_eq!(target.id(), read.wave.id());
            assert_eq!(target.payload(), read.wave.payload());
            assert!(sum > 0.001);
            count += 1;
        }
        assert!(a.try_recv(&m)?.is_none());
        assert_eq!(a.exposure(&m, target.channel(), None), Some(sum));
        assert_eq!(b.exposure(&m, target.channel(), None), Some(sum));
        assert_eq!(m.sheet().body(SITE), copy.sheet().body(SITE));
        assert_eq!(m.sheet().balance(), copy.sheet().balance());
    }
    assert_eq!(count, 1);
    assert!((m.sheet().body(SITE).unwrap().absorbed - 10. * sum).abs() < 1e-13);
    Ok(())
}

#[test]
fn no_retroactive_exposure_across_gaps_or_reused_modes() -> Result {
    let mut m = medium()?;
    assert!(m
        .station([3., 2.], "job.*")?
        .with_absorbed_energy_threshold(0.)
        .is_err());
    assert!(m
        .body_station(SITE, "job.*")?
        .with_absorbed_energy_threshold(f64::NAN)
        .is_err());
    let mut r = m
        .body_station(SITE, "job.*")?
        .with_absorbed_energy_threshold(0.)?;
    let job = emit(&mut m, "job.first", 1.)?;
    for _ in 0..4 {
        m.advance()?;
    }
    assert!(m.sheet().body(SITE).unwrap().absorbed > 0.);
    assert!(r.try_recv(&m)?.is_none());
    for _ in 0..2 {
        m.advance()?;
    }
    assert!(r.try_recv(&m)?.is_none());
    assert_eq!(r.exposure(&m, job.channel(), None), Some(0.));
    m.advance()?;
    assert_eq!(r.try_recv(&m)?.unwrap().wave.id(), job.id());
    assert!(m.body_absorbed(SITE, job.channel(), None).unwrap() > 0.);
    m.absorb()?;
    let next = emit(&mut m, "job.next", 1.)?;
    assert_eq!(m.rank(), 1);
    assert_eq!(m.body_absorbed(SITE, next.channel(), None), Some(0.));
    assert!(r.try_recv(&m)?.is_none());
    m.advance()?;
    assert_eq!(r.try_recv(&m)?.unwrap().wave.id(), next.id());
    Ok(())
}

#[test]
fn an_extraction_keeps_the_frame_and_the_host_but_retires_the_reader() -> Result {
    let mut m = medium()?;
    let mut sensor = m.body_station(SITE, "job.*")?;
    m.heat_body(SITE, 0.05)?;
    m.boost(Wind::new(0.3, -0.12)?)?;
    for _ in 0..48 {
        m.advance()?;
    }
    let p = m.sheet().body(SITE).unwrap().position;
    assert!(p[0] > 4.);
    let first = emit(&mut m, "job.first", 1.)?;
    assert_eq!(sensor.try_recv(&m)?.unwrap().wave.id(), first.id());
    let mut kept = m.fork_simulation()?;
    let mut still = kept.body_station(SITE, "job.*")?;
    let before = m.now();
    let receipt = m.remove_body(SITE)?;
    assert!(receipt.thermal.energy > 0.);
    assert_eq!(m.now(), before);
    assert!(m.sheet().body(SITE).is_none());
    assert!(m.body_station(SITE, "job.*").is_err());
    assert!(m.heat_body(SITE, 0.1).is_err());
    assert!(m.remove_body(SITE).is_err());
    assert_eq!(m.rank(), 1);
    assert_eq!(still.try_recv(&kept)?.unwrap().wave.id(), first.id());
    let mut lab = m.station(p, "job.*")?;
    assert_eq!(lab.try_recv(&m)?.unwrap().wave.id(), first.id());
    let next = emit(&mut m, "job.next", 1.)?;
    assert!(sensor.try_recv(&m)?.is_none());
    assert_eq!(lab.try_recv(&m)?.unwrap().wave.id(), next.id());
    let b = kept.sheet().body(SITE).unwrap();
    kept.advance()?;
    assert!(kept.sheet().body(SITE).unwrap().absorbed > b.absorbed);
    Ok(())
}

#[test]
fn heating_or_extracting_a_body_alone_cannot_create_a_message() -> Result {
    let mut m = medium()?;
    m.heat_body(SITE, 0.02)?;
    let mut r = m.station([3., 2.], "job.*")?;
    for i in 0..30 {
        if i == 15 {
            m.remove_body(SITE)?;
        }
        m.advance()?;
        assert_eq!(m.rank(), 0);
        assert!(r.try_recv(&m)?.is_none());
        assert_eq!(m.sheet().balance().optical, 0.);
    }
    let base = ElasticSheet::<1>::uniform(3, 3, Material::REFERENCE, 0.08)?;
    assert!(SpatialAether::new(base, AetherConfig::default(), 1.)?
        .fork_simulation()
        .is_err());
    Ok(())
}

#[test]
fn a_transparent_body_cannot_pass_an_absorbed_work_gate() -> Result {
    let mut m = receiver(0.)?;
    m.heat_body(SITE, 0.1)?;
    let wave = emit(&mut m, "job.light", 1.)?;
    let mut calorimeter = m
        .body_station(SITE, "job.*")?
        .with_absorbed_energy_threshold(0.)?;
    let mut passive = m.body_station(SITE, "job.*")?;
    assert!(calorimeter.try_recv(&m)?.is_none());
    m.advance()?;
    assert!(calorimeter.try_recv(&m)?.is_none());
    assert_eq!(calorimeter.exposure(&m, wave.channel(), None), Some(0.));
    assert_eq!(passive.try_recv(&m)?.unwrap().wave.id(), wave.id());
    assert_eq!(m.sheet().body(SITE).unwrap().absorbed, 0.);
    Ok(())
}
