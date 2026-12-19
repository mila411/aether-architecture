//! A physical birth, a receiver join and a new wave are three distinct events.
use aether_core::{
    spatial::{Dissipation, ElasticSheet, Material, MobileBody},
    AetherConfig, SpatialAether, Wave,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
type Space = SpatialAether<4>;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const BODY: MobileBody = MobileBody {
    mass: 0.8,
    capacity: 0.2,
    absorption: 2.,
    radius: 2.1,
    drag: 0.08,
    conductance: 0.04,
};
const X: [f64; 2] = [7., 4.];

fn sheet() -> Result<ElasticSheet<4>> {
    Ok(ElasticSheet::uniform(13, 9, Material::REFERENCE, 0.08)?
        .with_dissipation(Dissipation::default())?)
}

fn make(ttl: u64) -> Result<Space> {
    Ok(Space::simulated(
        sheet()?,
        AetherConfig {
            max_age_ms: ttl,
            ..Default::default()
        },
        0.005,
        DateTime::<Utc>::UNIX_EPOCH,
        TimeDelta::milliseconds(80),
    )?
    .with_material_attenuation())
}

fn launch(s: &mut Space) -> Result<Wave> {
    let wave = Wave::builder("past.ask")
        .timestamp(s.now())
        .payload(json!({"x":13}))
        .build();
    emit_and_leave(s, &wave)?;
    Ok(wave)
}

fn emit_and_leave(s: &mut Space, wave: &Wave) -> Result {
    let source = s.spawn_mobile(BODY, [3., 4.], [0.; 2])?;
    assert!(s.emit_mobile(source, wave.clone(), 0.12, [0.7, 0.])?);
    let b = s.remove_mobile(source)?;
    assert!(b.velocity[0] < 0. && b.emitted_work > b.kinetic());
    assert!(s.sheet().balance().optical > 0.);
    Ok(())
}

#[test]
fn a_free_pulse_responds_to_matter_and_ignores_message_expiry() -> Result {
    // The control has a driver and an absorber, no Wave, policy or station.
    let mut bare = sheet()?;
    let source = bare.spawn_mobile(BODY, [3., 4.], [0.; 2])?;
    bare.flash_mobile(source, [0.12, 0., 0., 0.], [0.7, 0.])?;
    bare.remove_mobile(source)?;

    let mut live = make(300_000)?;
    let mut expired = make(600)?;
    let wave = launch(&mut live)?;
    emit_and_leave(&mut expired, &wave)?;
    for _ in 0..16 {
        bare.advance()?;
        live.advance()?;
        expired.advance()?;
    }

    // Fork the same field before introducing matter. This fourth sheet
    // stays empty, so any later difference is due to the physical body.
    let mut empty = bare.clone();
    let absorber = bare.spawn_mobile(BODY, X, [0.; 2])?;
    assert_eq!(empty.balance().optical, bare.balance().optical);
    let a = live.spawn_mobile(BODY, X, [0.; 2])?;
    let b = expired.spawn_mobile(BODY, X, [0.; 2])?;
    let mut live_reader = live
        .mobile_station(a, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    let mut expired_reader = expired
        .mobile_station(b, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    let mut deliveries = 0;
    for tick in 16..=96 {
        if tick > 16 {
            empty.advance()?;
            bare.advance()?;
            live.advance()?;
            expired.advance()?;
        }
        if let Some(hit) = live_reader.try_recv(&live)? {
            assert_eq!(hit.wave.id(), wave.id());
            deliveries += 1;
        }
        assert!(expired_reader.try_recv(&expired)?.is_none());
        // Changing only the deadline cannot change the dynamics. Neither
        // reader has an actuator or sends a reply in this experiment.
        let s = live.sheet();
        let balance = s.balance();
        let sample = s.at(X).unwrap();
        let coded = s.mobile(a).unwrap();
        assert_eq!(balance, expired.sheet().balance());
        assert_eq!(coded, expired.sheet().mobile(b).unwrap());
        assert_eq!(sample, expired.sheet().at(X).unwrap());

        // Normalizing a coded pulse can round the prescribed impulse.
        let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-11, "tick {tick}: {x} vs {y}");
        let raw = bare.mobile(absorber).unwrap();
        let reference = bare.balance();
        let local = bare.at(X).unwrap();
        close(reference.optical, balance.optical);
        close(reference.thermal, balance.thermal);
        close(reference.kinetic, balance.kinetic);
        close(reference.strain, balance.strain);
        close(local.light[0], sample.light[0]);
        close(local.light_rate[0], sample.light_rate[0]);
        close(raw.absorbed, coded.absorbed);
        for k in 0..2 {
            close(raw.position[k], coded.position[k]);
            close(raw.velocity[k], coded.velocity[k]);
        }
    }
    assert_eq!(deliveries, 1);
    let body = bare.mobile(absorber).unwrap();
    assert!(body.absorbed > 1e-8);
    let dx = body.position[0] - X[0];
    let vacant = empty.balance().optical;
    let occupied = bare.balance().optical;
    assert!(dx.abs() > 1e-11);
    assert!((vacant - occupied).abs() > 1e-11);
    println!(
        "tick=96 optical_without_body={vacant:.9e} optical_with_body={occupied:.9e} absorbed={:.9e} dx={dx:.9e}",
        body.absorbed
    );
    Ok(())
}

#[test]
fn a_node_born_after_its_source_left_reads_the_old_wave_once() -> Result {
    let mut s = make(300_000)?;
    let wave = launch(&mut s)?;
    for _ in 0..20 {
        s.advance()?;
    }
    let mut erased = s.fork_simulation()?;
    let rank = s.rank();
    let now = s.now();
    let energy = s.sheet().balance().optical;
    let id = s.spawn_mobile(BODY, X, [0.; 2])?;
    assert_eq!(s.rank(), rank);
    assert_eq!(s.sheet().balance().optical, energy);
    assert_eq!(s.now(), now);
    let mut r = s
        .mobile_station(id, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    assert!(r.try_recv(&s)?.is_none());
    assert_eq!(r.exposure(&s, wave.channel(), None), Some(0.));
    let mut delivered = 0;
    for _ in 0..90 {
        s.advance()?;
        if let Some(event) = r.try_recv(&s)? {
            assert_eq!(wave.id(), event.wave.id());
            assert_eq!(event.wave.payload(), wave.payload());
            assert_eq!(wave.timestamp(), event.wave.timestamp());
            assert_eq!(s.sheet().tick(), event.tick);
            assert_eq!(s.mobile_level(id, wave.channel(), None), Some(event.level));
            delivered += 1;
        }
    }
    assert_eq!(delivered, 1);
    assert_eq!(
        s.mobile_absorbed(id, wave.channel(), None),
        Some(s.sheet().mobile(id).unwrap().last_absorbed[0])
    );
    assert!(erased.absorb()? > 0.);
    let id = erased.spawn_mobile(BODY, X, [0.; 2])?;
    let mut none = erased.mobile_station(id, "past.*")?;
    for _ in 0..90 {
        erased.advance()?;
        assert!(none.try_recv(&erased)?.is_none());
    }
    assert_eq!(erased.sheet().mobile(id).unwrap().absorbed, 0.);
    Ok(())
}

#[test]
fn a_hot_contact_cannot_bypass_the_original_expiry() -> Result {
    let mut s = make(600)?;
    let wave = launch(&mut s)?;
    for _ in 0..16 {
        s.advance()?;
    }
    let id = s.spawn_mobile(BODY, X, [0.; 2])?;
    let mut r = s
        .mobile_station(id, "past.ask")?
        .with_absorbed_energy_threshold(0.)?;
    let mut max = 0_f64;
    for _ in 0..80 {
        assert!(r.try_recv(&s)?.is_none());
        max = max.max(s.mobile_level(id, wave.channel(), None).unwrap());
        s.advance()?;
    }
    assert!(max > 0.01 && s.sheet().mobile(id).unwrap().absorbed > 1e-8);
    Ok(())
}

#[test]
fn a_reader_cannot_inherit_heat_or_a_reused_band_or_cross_a_fork() -> Result {
    let mut s = make(300_000)?;
    let job = launch(&mut s)?;
    let id = s.spawn_mobile(BODY, X, [0.01, 0.])?;
    for _ in 0..42 {
        s.advance()?;
    }
    assert!(s.sheet().mobile(id).unwrap().absorbed > 0.);
    let mut r = s
        .mobile_station(id, "past.*")?
        .with_absorbed_energy_threshold(0.)?;
    assert!(r.try_recv(&s)?.is_none());
    assert_eq!(r.exposure(&s, job.channel(), None), Some(0.));
    s.advance()?;
    s.advance()?;
    assert!(r.try_recv(&s)?.is_none());
    let mut twin = s.fork_simulation()?;
    assert!(r.try_recv(&twin).is_err());
    s.advance()?;
    twin.advance()?;
    assert_eq!(s.sheet().mobile(id), twin.sheet().mobile(id));
    assert_eq!(r.try_recv(&s)?.unwrap().wave.id(), job.id());
    let dose = r.exposure(&s, job.channel(), None);
    assert!(r.try_recv(&s)?.is_none());
    assert_eq!(r.exposure(&s, job.channel(), None), dose);
    s.absorb()?;
    let next = launch(&mut s)?;
    assert_eq!(s.mobile_absorbed(id, next.channel(), None), Some(0.));
    assert!(r.try_recv(&s)?.is_none());
    let p = s.remove_mobile(id)?.position;
    let replacement = s.spawn_mobile(BODY, p, [0.; 2])?;
    assert_ne!(id, replacement);
    assert!(s.mobile_station(id, "past.*").is_err());
    assert!(s.mobile_absorbed(id, next.channel(), None).is_none());
    for _ in 0..60 {
        s.advance()?;
        assert!(r.try_recv(&s)?.is_none());
    }
    assert!(s.sheet().mobile(replacement).unwrap().absorbed > 0.);
    Ok(())
}

#[test]
fn rejected_drives_cannot_leave_a_code_direction_or_a_kick() -> Result {
    let mut s = make(300_000)?;
    let id = s.spawn_mobile(BODY, X, [0.; 2])?;
    let wave = Wave::builder("test").timestamp(s.now()).build();
    let before = s.sheet().balance();
    for bad in [-1., 0., f64::NAN, f64::MAX] {
        assert!(s.emit_mobile(id, wave.clone(), bad, [1., 0.]).is_err());
        assert_eq!(s.rank(), 0);
        assert_eq!(s.sheet().balance(), before);
    }
    assert_eq!(s.level_bound(), f64::INFINITY);
    s.remove_mobile(id)?;
    assert!(s.emit_mobile(id, wave, 1., [0.; 2]).is_err());
    assert_eq!(s.rank(), 0);
    assert_eq!(s.level_bound(), 0.);
    Ok(())
}

#[test]
fn a_single_late_subscription_recovers_independent_frames_without_a_sender() -> Result {
    let mut s = make(300_000)?;
    let source = s.spawn_mobile(BODY, [3., 4.], [0.; 2])?;
    let mut sent = Vec::new();
    for n in 0..3 {
        let w = Wave::builder(format!("past.band{n}"))
            .timestamp(s.now())
            .payload(json!({"n": n}))
            .build();
        assert!(s.emit_mobile(source, w.clone(), 0.09, [0.7, 0.])?);
        sent.push(w);
        for _ in 0..8 {
            s.advance()?;
        }
    }
    s.remove_mobile(source)?;
    assert_eq!(s.sheet().mobile_count(), 0);
    let id = s.spawn_mobile(BODY, X, [-0.05, 0.])?;
    let mut wildcard = s
        .mobile_station(id, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    let mut vacant = s.mobile_station(id, "other.*")?;
    let mut received = [false; 3];
    assert!(wildcard.try_recv(&s)?.is_none());
    for _ in 0..105 {
        s.advance()?;
        assert!(vacant.try_recv(&s)?.is_none());
        while let Some(reading) = wildcard.try_recv(&s)? {
            let i = sent
                .iter()
                .position(|w| w.id() == reading.wave.id())
                .ok_or("unknown message")?;
            assert!(!received[i]);
            received[i] = true;
            assert_eq!(reading.wave.timestamp(), sent[i].timestamp());
            assert_eq!(reading.wave.payload(), sent[i].payload());
            assert!(wildcard.exposure(&s, reading.wave.channel(), None).unwrap() > 1e-8);
        }
    }
    assert_eq!(received, [true; 3]);
    assert!(s.sheet().mobile(id).unwrap().position[0] < X[0]);
    Ok(())
}

#[test]
fn two_readers_share_one_physical_contact_without_sharing_a_cursor() -> Result {
    let mut s = make(300_000)?;
    let wave = launch(&mut s)?;
    let id = s.spawn_mobile(BODY, X, [-0.02, 0.])?;
    let mut unobserved = s.fork_simulation()?;
    let mut first = s
        .mobile_station(id, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    let mut second = s
        .mobile_station(id, "past.*")?
        .with_absorbed_energy_threshold(1e-8)?;
    let mut seen = [0, 0];
    let mut opened = false;
    for _ in 0..100 {
        if let Some(hit) = first.try_recv(&s)? {
            assert_eq!(hit.wave.id(), wave.id());
            seen[0] += 1;
            opened = true;
            // Begin the later observation on exactly this tick.
            assert!(second.try_recv(&s)?.is_none());
            assert_eq!(second.exposure(&s, wave.channel(), None), Some(0.));
        }
        if opened {
            if let Some(hit) = second.try_recv(&s)? {
                assert_eq!(hit.wave.id(), wave.id());
                seen[1] += 1;
            }
        }
        s.advance()?;
        unobserved.advance()?;
        assert_eq!(s.sheet().mobile(id), unobserved.sheet().mobile(id));
        assert_eq!(s.sheet().balance(), unobserved.sheet().balance());
    }
    assert_eq!(seen, [1, 1]);
    let dose = |reader: &aether_core::Station| reader.exposure(&s, wave.channel(), None).unwrap();
    assert!(dose(&first) > dose(&second));
    Ok(())
}
