//! The local clock, message modes and weak test fields share one successful tick.
use aether_core::{
    spatial::{ElasticSheet, LightDrag, LightProbes, Material, Wind},
    AetherConfig, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

fn space() -> SpatialAether<1> {
    SpatialAether::simulated(
        ElasticSheet::uniform(7, 5, Material::REFERENCE, 0.08).unwrap(),
        AetherConfig::default(),
        0.1,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )
    .unwrap()
    .with_material_attenuation()
}

#[test]
fn weak_light_advances_the_clock_without_emitting_or_filling_a_slot() {
    let mut air = space();
    let start = air.now();
    let mut probe = LightProbes::launch(air.sheet(), [LightDrag::FULL], 1., |_| 1.).unwrap();
    let mut rx = air.station([3., 2.], "jobs.a").unwrap();
    for _ in 0..3 {
        air.advance_with_probes(&mut probe).unwrap();
        assert!(rx.try_recv(&air).unwrap().is_none());
        assert_eq!(air.rank(), 0);
    }
    assert_eq!(air.now(), start + TimeDelta::milliseconds(240));
    assert_eq!(air.sheet().balance().energy(), 0.);
    let wave = Wave::builder("jobs.a")
        .timestamp(air.now())
        .payload(json!(42))
        .build();
    assert!(air.emit_at([3., 2.], wave).unwrap());
    air.advance_with_probes(&mut probe).unwrap();
    let read = rx.try_recv(&air).unwrap().unwrap();
    assert_eq!(read.wave.payload(), &json!(42));
    assert_eq!(read.tick, probe.tick());
    assert_eq!(air.rank(), 1);
}

#[test]
fn an_underresolved_or_stale_reference_cannot_move_the_clock() {
    let mut air = space();
    let mut p = LightProbes::launch(air.sheet(), [LightDrag::NONE], 0.001, |_| 1.).unwrap();
    air.boost(Wind::new(50., 0.).unwrap()).unwrap();
    let before = air.sheet().balance();
    let start = air.now();
    assert!(air.advance_with_probes(&mut p).is_err());
    assert_eq!(air.now(), start);
    assert_eq!(air.sheet().balance(), before);
    assert_eq!(p.tick(), 0);
    air.boost(Wind::new(-50., 0.).unwrap()).unwrap();
    air.advance().unwrap();
    assert!(air.advance_with_probes(&mut p).is_err());
    assert_eq!(air.now(), start + TimeDelta::milliseconds(80));
    assert_eq!(air.sheet().tick(), 1);
    assert_eq!(p.tick(), 0);
}
