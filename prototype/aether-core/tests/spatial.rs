//! Real Wave frames between lab stations. All tests use a caller-driven
//! clock and no broker, network, credentials or on-disk data.
use aether_core::{
    Aether, AetherConfig, AetherError, Channel, SpatialAether, Station, Vibrator, Wave,
};
use aether_optics::{ElasticSheet, Material, Wind};
use chrono::{TimeDelta, Utc};
use serde_json::json;

const AT: [f64; 2] = [6., 6.];
const EAR: [f64; 2] = [10., 6.];

fn policy() -> AetherConfig {
    AetherConfig {
        attenuation_factor: 1.,
        decay_time_ms: 3_600_000,
        interference_window_ms: 0,
        ..Default::default()
    }
}
fn space<const N: usize>(p: AetherConfig) -> SpatialAether<N> {
    let sheet = ElasticSheet::uniform(17, 13, Material::REFERENCE, 0.1).unwrap();
    SpatialAether::new(sheet, p, 0.3).unwrap()
}
fn signal(text: &str) -> Wave {
    Wave::builder("room.data")
        .source("test")
        .phase(0.37)
        .payload(json!({"value":text}))
        .metadata(json!({"label":"light λ"}))
        .build()
}
fn wait<const N: usize>(s: &mut SpatialAether<N>, rx: &mut Station) -> Wave {
    for _ in 0..85 {
        s.advance().unwrap();
        if let Some(read) = rx.try_recv(s).unwrap() {
            return read.wave;
        }
    }
    panic!("signal did not arrive")
}

#[test]
fn pulse_sent_before_subscription_reaches_independent_observers_once() {
    let mut s = space::<2>(policy());
    let wave = signal("first passage Δ");
    let id = *wave.id();
    assert!(s.emit_at(AT, wave).unwrap());
    for _ in 0..12 {
        s.advance().unwrap();
    }
    let mut exact = s.station(EAR, "room.data").unwrap();
    let mut other = s.station(EAR, "room.*").unwrap();
    let mut silent = s.station(EAR, "unrelated").unwrap();
    let mut remote = s.station([40., 0.], "*").unwrap();
    assert!(exact.try_recv(&s).unwrap().is_none());
    let w = wait(&mut s, &mut exact);
    assert_eq!(*w.id(), id);
    assert_eq!(w.propagation_count(), 1);
    assert_eq!(w.source(), Some("test"));
    assert_eq!(w.metadata()["label"], "light λ");
    assert_eq!(w.payload()["value"], "first passage Δ");
    assert!(w.amplitude().value() > 0.01 && w.amplitude().value() < 0.2);
    let r = other.try_recv(&s).unwrap().unwrap();
    assert_eq!(*r.wave.id(), id);
    assert_eq!(r.tick, s.sheet().tick());
    assert_eq!(s.rank(), 1);
    for _ in 0..8 {
        for station in [&mut exact, &mut other, &mut silent, &mut remote] {
            assert!(station.try_recv(&s).unwrap().is_none());
        }
        s.advance().unwrap();
    }
    assert!(s.absorb().unwrap() > 0.);
    assert_eq!(s.rank(), 0);
    assert_eq!(s.sheet().balance().optical, 0.);
    assert!(s.station(EAR, "*").unwrap().try_recv(&s).unwrap().is_none());
}

#[test]
fn overlapping_frames_can_collide_while_other_bands_are_readable() {
    let mut s = space::<4>(policy());
    for name in ["cat", "dog"] {
        s.emit_at(AT, signal(name)).unwrap();
    }
    for key in ["a", "b"] {
        let w = Wave::builder("room.data")
            .interference_key(key)
            .payload_bytes(vec![0, 1, 2, 255].into())
            .build();
        s.emit_at(AT, w).unwrap();
    }
    assert_eq!(s.rank(), 4);
    let mut rx = s.station(EAR, "*").unwrap();
    let mut received = vec![];
    for _ in 0..68 {
        s.advance().unwrap();
        while let Some(r) = rx.try_recv(&s).unwrap() {
            assert_eq!(r.wave.payload_bytes().unwrap().as_ref(), [0, 1, 2, 255]);
            received.push(r.wave.interference_key().unwrap().to_owned());
        }
    }
    assert_eq!(received, ["a", "b"]);
}

#[test]
fn local_validation_capacity_and_absorption_are_explicit() {
    let mut s = space::<1>(AetherConfig {
        auth_token: Some("local-example".into()),
        allowed_sources: vec!["test".into()],
        max_propagation: 1,
        ..policy()
    });
    let authorize = |mut w: Wave| {
        w.set_auth_token("local-example");
        w
    };
    assert!(s.station(EAR, "bad..pattern").is_err());
    assert!(s.station([f64::NAN, 0.], "*").is_err());
    assert!(s.emit_at(AT, signal("missing")).is_err());
    assert!(s
        .emit_at(AT, authorize(Wave::builder("room.data").build()))
        .is_err());
    assert!(s.emit_at([-5., 3.], authorize(signal("outside"))).is_err());
    assert!(s.emit_profile(authorize(signal("absent")), |_| 0.).is_err());
    assert!(s
        .emit_profile(authorize(signal("invalid")), |[x, _]| {
            if x > 8. {
                f64::NAN
            } else {
                0.1
            }
        })
        .is_err());
    let old = Wave::builder("room.data")
        .source("test")
        .timestamp(Utc::now() - TimeDelta::hours(1))
        .build();
    assert!(!s.emit_at(AT, authorize(old)).unwrap());
    assert_eq!(s.rank(), 0);
    assert_eq!(s.sheet().balance().energy(), 0.);
    s.emit_at(AT, authorize(signal("valid"))).unwrap();
    let before = s.sheet().balance();
    assert!(matches!(
        s.emit_at(AT, authorize(signal("too many"))),
        Err(AetherError::CapacityExceeded)
    ));
    assert_eq!(before, s.sheet().balance());
    let mut rx = s.station(EAR, "*").unwrap();
    let frame = wait(&mut s, &mut rx);
    assert!(frame.auth_token().is_none());
    assert!(!s.emit_at(AT, authorize(frame)).unwrap());
    let b = s.sheet().balance();
    s.absorb().unwrap();
    assert_eq!(s.sheet().balance().kinetic, b.kinetic);
    assert_eq!(s.sheet().balance().strain, b.strain);
    assert!(s.emit_at(AT, authorize(signal("next"))).unwrap());
    assert_eq!(wait(&mut s, &mut rx).payload()["value"], "next");
    assert!(rx.try_recv(&space::<1>(policy())).is_err());
    let mut tiny = space::<2>(AetherConfig {
        max_pending_bytes: 64,
        ..policy()
    });
    assert!(matches!(
        tiny.emit_at(AT, signal("large")),
        Err(AetherError::CapacityExceeded)
    ));
    assert_eq!(tiny.sheet().balance().energy(), 0.);
}

#[test]
fn drift_changes_delivery_times_and_reversing_it_swaps_the_receivers() {
    let run = |vx| {
        let mut s = space::<1>(policy());
        s.boost(Wind::new(vx, 0.).unwrap()).unwrap();
        let mut stations = [[4., 6.], [12., 6.]].map(|p| s.station(p, "room.*").unwrap());
        s.emit_at([8., 6.], signal("time")).unwrap();
        let mut tick = [0; 2];
        for _ in 0..80 {
            s.advance().unwrap();
            for (j, rx) in stations.iter_mut().enumerate() {
                if let Some(r) = rx.try_recv(&s).unwrap() {
                    tick[j] = r.tick;
                }
            }
        }
        assert!(!tick.contains(&0));
        tick
    };
    let rest = run(0.);
    let [left, right] = run(0.15);
    assert_eq!(rest[0], rest[1]);
    assert!(left > rest[0] && right < rest[0]);
    assert_eq!(run(-0.15), [right, left]);
}

#[tokio::test]
async fn existing_vibrator_and_subscriptions_can_exchange_a_wave_across_the_sheet() {
    let input = Aether::new(policy());
    let output = Aether::new(policy());
    let mut source = input.subscribe(&Channel::new("room.*")).await;
    let mut sink = output.subscribe(&Channel::new("room.data")).await;
    let sender = Vibrator::create("instrument", &input).await;
    let w = signal("service");
    let id = *w.id();
    sender.emit(w).await.unwrap();
    input.flush().await.unwrap();
    let mut s = space::<2>(policy());
    s.emit_at(AT, source.try_recv().unwrap()).unwrap();
    assert!(sink.try_recv().is_err());
    let mut pickup = s.station(EAR, "room.*").unwrap();
    output.emit(wait(&mut s, &mut pickup)).await.unwrap();
    output.flush().await.unwrap();
    let delivered = sink.try_recv().unwrap();
    assert_eq!(*delivered.id(), id);
    assert_eq!(delivered.propagation_count(), 3);
    assert_eq!(delivered.payload()["value"], "service");
    assert_eq!(delivered.source(), Some("instrument"));
}

#[test]
fn a_slow_path_can_outlive_its_message_while_the_field_remains() {
    let sheet = || ElasticSheet::<1>::uniform(17, 13, Material::REFERENCE, 0.1).unwrap();
    let cfg = AetherConfig {
        max_age_ms: 3000,
        ..policy()
    };
    let start = chrono::DateTime::<Utc>::UNIX_EPOCH;
    let simulate = |step| SpatialAether::simulated(sheet(), cfg.clone(), 0.3, start, step);
    assert!(simulate(TimeDelta::zero()).is_err());
    let mut fast = simulate(TimeDelta::milliseconds(50)).unwrap();
    let mut slow = simulate(TimeDelta::milliseconds(100)).unwrap();
    let wave = Wave::builder("room.data").timestamp(start).build();
    assert!(fast.emit_at(AT, wave.clone()).unwrap());
    assert!(slow.emit_at(AT, wave).unwrap());
    for _ in 0..55 {
        fast.advance().unwrap();
        slow.advance().unwrap();
    }
    assert_eq!(fast.now() - start, TimeDelta::milliseconds(2750));
    assert_eq!(slow.now() - start, TimeDelta::milliseconds(5500));
    assert_eq!(fast.sheet().balance(), slow.sheet().balance());
    let level = slow
        .level_at(EAR, &Channel::new("room.data"), None)
        .unwrap();
    assert!(level > 0.01);
    let mut first = fast.station(EAR, "*").unwrap();
    let mut second = slow.station(EAR, "*").unwrap();
    assert!(first.try_recv(&fast).unwrap().is_some());
    assert!(second.try_recv(&slow).unwrap().is_none());
    assert!(slow.absorb().unwrap() > 0.);
    assert_eq!(slow.now() - start, TimeDelta::milliseconds(5500));

    let mut end = SpatialAether::simulated(
        sheet(),
        cfg,
        0.3,
        chrono::DateTime::<Utc>::MAX_UTC,
        TimeDelta::milliseconds(1),
    )
    .unwrap();
    assert!(end.advance().is_err());
    assert_eq!(end.sheet().tick(), 0);
    assert_eq!(end.now(), chrono::DateTime::<Utc>::MAX_UTC);
}

// Scaling ρ or G changes the physical clock. At matched times the full
// nonlinear solution has the same positions and scaled velocities.
#[test]
fn material_parameters_set_message_timing_without_an_arrival_rule() {
    let start = chrono::DateTime::<Utc>::UNIX_EPOCH;
    let wave = Wave::builder("room.data")
        .timestamp(start)
        .payload(json!(22))
        .build();
    let receive = |density, shear, dt_us: i64, threshold| {
        let material = Material::new(density, shear).unwrap();
        let sheet = ElasticSheet::<1>::uniform(17, 13, material, dt_us as f64 / 1e6).unwrap();
        let mut air =
            SpatialAether::simulated(sheet, policy(), 0.3, start, TimeDelta::microseconds(dt_us))
                .unwrap();
        assert!(air.emit_at(AT, wave.clone()).unwrap());
        let mut station = air
            .station(EAR, "*")
            .unwrap()
            .with_threshold(threshold)
            .unwrap();
        for _ in 0..150 {
            air.advance().unwrap();
            if let Some(r) = station.try_recv(&air).unwrap() {
                assert_eq!(r.wave.id(), wave.id());
                assert_eq!(r.wave.payload(), &json!(22));
                let time = (air.now() - start).num_milliseconds();
                println!(
                    "ρ={density} G={shear}, received at {time} ms, level {}",
                    r.level
                );
                return (time, r.level);
            }
        }
        panic!("no observation");
    };
    // Scale the detection floor with the measured quantity D_t u.
    let (time, level) = receive(1., 1., 50_000, 0.02);
    for (rho, g, step, speed) in [
        (4., 1., 100_000, 0.5),
        (1., 4., 25_000, 2.),
        (4., 4., 50_000, 1.),
    ] {
        let (t, a) = receive(rho, g, step, 0.02 * speed);
        assert_eq!(t as f64 * speed, time as f64);
        assert!((a - speed * level).abs() < 1e-12);
    }
}

// Fix both the clock and the stations. Traversal time alone does not
// predict reception. A density jump can also lower the detected level.
#[test]
fn a_material_interface_changes_which_stations_can_read_the_wave() {
    let start = chrono::DateTime::<Utc>::UNIX_EPOCH;
    let wave = Wave::builder("room.data")
        .timestamp(start)
        .payload(json!(22))
        .build();
    let dense = Material::new(4., 1.).unwrap();
    let run = |interface| {
        let sheet = ElasticSheet::<1>::from_fn(17, 13, 1., 0.05, |x, _| {
            if x < interface {
                Material::REFERENCE
            } else {
                dense
            }
        })
        .unwrap();
        let mut air =
            SpatialAether::simulated(sheet, policy(), 0.3, start, TimeDelta::milliseconds(50))
                .unwrap();
        assert!(air.emit_at(AT, wave.clone()).unwrap());
        let mut stations = [0.01, 0.02].map(|threshold| {
            air.station(EAR, "*")
                .unwrap()
                .with_threshold(threshold)
                .unwrap()
        });
        let mut first = [None; 2];
        let mut peak = 0_f64;
        for _ in 0..240 {
            air.advance().unwrap();
            peak = peak.max(air.level_at(EAR, wave.channel(), None).unwrap());
            for (station, t) in stations.iter_mut().zip(&mut first) {
                if t.is_none() {
                    if let Some(r) = station.try_recv(&air).unwrap() {
                        assert_eq!(r.wave.id(), wave.id());
                        *t = Some((air.now() - start).num_milliseconds());
                    }
                }
            }
        }
        println!("dense from x={interface}, first in ms {first:?}, peak {peak:.8}");
        (first, peak)
    };
    let (free, _) = run(16);
    let (mixed, peak) = run(8);
    let (uniform, _) = run(0);
    assert!(free.iter().all(Option::is_some) && uniform.iter().all(Option::is_some));
    assert!(mixed[0].is_some() && mixed[1].is_none());
    assert!(free[0] < uniform[0] && uniform[0] < mixed[0]);
    assert!((0.01..0.02).contains(&peak));
}
