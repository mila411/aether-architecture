use aether_core::{Aether, AetherConfig, AetherError, Channel, Vibrator, Wave};
use chrono::{TimeDelta, Utc};
use serde_json::json;
use std::f64::consts::PI;
use tokio::sync::broadcast::error::TryRecvError;
use tokio::time::{advance, timeout, Duration, Instant};

fn signal(ch: &str, strength: f64, message: &str) -> Wave {
    Wave::builder(ch)
        .amplitude(strength)
        .payload(json!(message))
        .build()
}

#[tokio::test(start_paused = true)]
async fn stronger_successor_replaces_weak_only_within_its_band() {
    let a = Aether::default();
    let mut all = a.subscribe(&Channel::new("*")).await;
    let mut pattern = a.subscribe(&Channel::new("a.*")).await;
    let mut exact = a.subscribe(&Channel::new("a.value")).await;
    let start = Instant::now();
    a.emit(signal("a.value", 0.1, "weak")).await.unwrap();
    a.emit(signal("a.value.deep", 0.1, "deep")).await.unwrap();
    a.emit(
        Wave::builder("a.value")
            .amplitude(0.1)
            .interference_key("other")
            .payload(json!("separate"))
            .build(),
    )
    .await
    .unwrap();
    advance(Duration::from_millis(12)).await;
    assert!(matches!(all.try_recv(), Err(TryRecvError::Empty)));
    a.emit(signal("a.value", 0.9, "strong")).await.unwrap();
    a.flush().await.unwrap();
    assert!(start.elapsed() >= Duration::from_millis(32));
    assert_eq!(all.try_recv().unwrap().payload(), "deep");
    for rx in [&mut pattern, &mut exact, &mut all] {
        assert_eq!(rx.try_recv().unwrap().payload(), "separate");
        assert_eq!(rx.try_recv().unwrap().payload(), "strong");
        assert!(matches!(rx.try_recv(), Err(TryRecvError::Empty)));
    }
    let stats = a.stats().await;
    assert_eq!((stats.total_waves, stats.suppressed_waves), (3, 1));
}

// J1 and J2 use the public subscription boundary from the transport
// protocol. The UTC clock never decides the order of these operations.
#[tokio::test(start_paused = true)]
async fn join_during_hold_observes_a_wave_emitted_to_an_empty_medium() {
    let a = Aether::default();
    let wave = signal("room.temp", 1., "in flight");
    let id = *wave.id();
    let start = Instant::now();
    a.emit(wave).await.unwrap();
    advance(Duration::from_millis(10)).await;
    let mut new = a.try_subscribe(&Channel::new("room.*")).await.unwrap();
    assert_eq!(start.elapsed(), Duration::from_millis(10));
    assert!(matches!(new.try_recv(), Err(TryRecvError::Empty)));
    a.flush().await.unwrap();
    assert!(start.elapsed() >= Duration::from_millis(20));
    assert_eq!(*new.try_recv().unwrap().id(), id);
    assert!(matches!(new.try_recv(), Err(TryRecvError::Empty)));
}

#[tokio::test(start_paused = true)]
async fn join_after_delivery_does_not_inherit_another_readers_backlog() {
    let a = Aether::default();
    let ch = Channel::new("room.*");
    let mut first = a.try_subscribe(&ch).await.unwrap();
    let old = signal("room.temp", 1., "queued");
    let old_id = *old.id();
    a.emit(old).await.unwrap();
    a.flush().await.unwrap();

    let mut new = a.try_subscribe(&ch).await.unwrap();
    assert!(matches!(new.try_recv(), Err(TryRecvError::Empty)));
    let probe = signal("room.temp", 1., "after join");
    let probe_id = *probe.id();
    assert_ne!(old_id, probe_id);
    a.emit(probe).await.unwrap();
    a.flush().await.unwrap();
    assert_eq!(*first.try_recv().unwrap().id(), old_id);
    for receiver in [&mut first, &mut new] {
        assert_eq!(*receiver.try_recv().unwrap().id(), probe_id);
        assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
    }
}

#[tokio::test(start_paused = true)]
async fn slow_reader_loses_only_unread_weaker_copies() {
    let a = Aether::default();
    let mut fast = a.subscribe(&Channel::new("sample")).await;
    let mut slow = a.subscribe(&Channel::new("*")).await;
    a.emit(signal("sample", 0.15, "old")).await.unwrap();
    a.flush().await.unwrap();
    let already_read = fast.try_recv().unwrap();
    advance(Duration::from_secs(3)).await;
    a.emit(signal("sample", 0.9, "new")).await.unwrap();
    a.flush().await.unwrap();
    assert_eq!(already_read.payload(), "old");
    assert_eq!(fast.try_recv().unwrap().payload(), "new");
    assert_eq!(slow.try_recv().unwrap().payload(), "new");
    assert_eq!(a.stats().await.revoked_waves, 1);
}

#[tokio::test(start_paused = true)]
async fn outside_window_without_unread_capture_both_are_observed() {
    let a = Aether::new(AetherConfig {
        capture_unread: false,
        ..Default::default()
    });
    let mut rx = a.subscribe(&Channel::new("*")).await;
    a.emit(signal("sample", 0.15, "old")).await.unwrap();
    a.flush().await.unwrap();
    a.emit(signal("sample", 0.9, "new")).await.unwrap();
    a.flush().await.unwrap();
    assert_eq!(rx.try_recv().unwrap().payload(), "old");
    assert_eq!(rx.try_recv().unwrap().payload(), "new");
}

#[tokio::test(start_paused = true)]
async fn opposite_phase_cancels_pair_but_distinct_in_phase_payloads_survive() {
    let a = Aether::default();
    let mut rx = a.subscribe(&Channel::new("*")).await;
    for (phase, value) in [(0.0, 1), (PI, 2), (0.0, 3), (2.0 * PI, 4)] {
        a.emit(
            Wave::builder("signal")
                .phase(phase)
                .payload(json!(value))
                .build(),
        )
        .await
        .unwrap();
    }
    a.flush().await.unwrap();
    assert_eq!(rx.try_recv().unwrap().payload(), 3);
    assert_eq!(rx.try_recv().unwrap().payload(), 4);
    assert_eq!(a.stats().await.suppressed_waves, 2);
}

#[tokio::test(start_paused = true)]
async fn older_delayed_frame_cannot_hide_fresher_data() {
    let a = Aether::default();
    let mut rx = a.subscribe(&Channel::new("*")).await;
    let timestamp = Utc::now() - TimeDelta::seconds(2);
    a.emit(signal("a", 0.1, "fresh")).await.unwrap();
    a.emit(
        Wave::builder("a")
            .timestamp(timestamp)
            .payload(json!("older"))
            .build(),
    )
    .await
    .unwrap();
    a.emit(signal("b", 0.9, "strong")).await.unwrap();
    a.emit(
        Wave::builder("b")
            .timestamp(timestamp)
            .amplitude(0.1)
            .build(),
    )
    .await
    .unwrap();
    a.flush().await.unwrap();
    assert_eq!(rx.try_recv().unwrap().payload(), "fresh");
    assert_eq!(rx.try_recv().unwrap().payload(), "older");
    assert_eq!(rx.try_recv().unwrap().payload(), "strong");
    assert_eq!(a.stats().await.suppressed_waves, 1);
}

#[tokio::test(start_paused = true)]
async fn saturated_field_allows_replacement_without_eviction_of_unrelated_records() {
    let a = Aether::new(AetherConfig {
        channel_buffer_size: 1,
        ..Default::default()
    });
    let mut rx = a.subscribe(&Channel::new("*")).await;
    a.emit(signal("a", 0.1, "weak")).await.unwrap();
    assert!(matches!(
        a.emit(signal("b", 1.0, "unrelated")).await,
        Err(AetherError::CapacityExceeded)
    ));
    a.emit(signal("a", 0.8, "strong")).await.unwrap();
    a.flush().await.unwrap();
    assert_eq!(rx.try_recv().unwrap().payload(), "strong");
}

#[tokio::test]
async fn elapsed_time_and_hops_are_each_charged_once() {
    let a = Aether::new(AetherConfig {
        attenuation_factor: 0.5,
        decay_time_ms: 60_000,
        max_propagation: 2,
        interference_window_ms: 0,
        capture_unread: false,
        ..Default::default()
    });
    let mut rx = a.subscribe(&Channel::new("*")).await;
    a.emit(
        Wave::builder("a")
            .timestamp(Utc::now() - TimeDelta::seconds(60))
            .build(),
    )
    .await
    .unwrap();
    for hop in 1..=2 {
        let received = rx.try_recv().unwrap();
        assert_eq!(received.propagation_count(), hop);
        let expected = (0.5_f64).powi(hop as i32) / std::f64::consts::E;
        assert!((received.amplitude().value() - expected).abs() < 0.001);
        a.emit(received).await.unwrap();
    }
    a.emit(signal("a", 0.02, "at floor after hop"))
        .await
        .unwrap();
    a.emit(
        Wave::builder("a")
            .timestamp(Utc::now() - TimeDelta::seconds(301))
            .build(),
    )
    .await
    .unwrap();
    assert!(matches!(rx.try_recv(), Err(TryRecvError::Empty)));
    assert_eq!(a.stats().await.expired_waves, 3);
}

#[tokio::test]
async fn physics_switch_preserves_hard_expiry_and_hop_limits() {
    let a = Aether::new(AetherConfig {
        enable_physics: false,
        max_propagation: 1,
        max_age_ms: 5000,
        ..Default::default()
    });
    let mut rx = a.subscribe(&Channel::new("*")).await;
    a.emit(signal("a", 0.1, "weak")).await.unwrap();
    a.emit(signal("a", 1.0, "strong")).await.unwrap();
    let first = rx.try_recv().unwrap();
    assert_eq!(first.amplitude().value(), 0.1);
    assert_eq!(rx.try_recv().unwrap().amplitude().value(), 1.0);
    a.emit(first).await.unwrap();
    a.emit(
        Wave::builder("a")
            .timestamp(Utc::now() - TimeDelta::seconds(10))
            .build(),
    )
    .await
    .unwrap();
    assert!(matches!(rx.try_recv(), Err(TryRecvError::Empty)));
}

#[tokio::test(start_paused = true)]
async fn overlapping_patterns_deliver_once_and_closed_receivers_terminate() {
    let a = Aether::default();
    let mut listener = Vibrator::create("listener", &a).await;
    for name in ["orders.*", "orders.created", "orders.*"] {
        listener.try_resonate_on(Channel::new(name)).await.unwrap();
    }
    assert_eq!(listener.resonant_channels().len(), 2);
    let sender = Vibrator::create("sender", &a).await;
    assert_eq!(a.stats().await.total_vibrators, 2);
    sender
        .emitter()
        .emit(Wave::builder("orders.created").source("forged").build())
        .await
        .unwrap();
    a.flush().await.unwrap();
    assert_eq!(listener.receive().await.unwrap().source(), Some("sender"));
    assert!(timeout(Duration::from_secs(1), listener.receive())
        .await
        .is_err());
    a.clear().await;
    assert!(listener.receive().await.is_none());
    drop(listener);
    assert_eq!(a.stats().await.total_vibrators, 1);
}

#[tokio::test(start_paused = true)]
async fn byte_budget_failure_cannot_displace_an_existing_wave() {
    let a = Aether::new(AetherConfig {
        max_pending_bytes: 1024,
        ..Default::default()
    });
    let mut rx = a.subscribe(&Channel::new("sample")).await;
    let small = bytes::Bytes::from_static(&[0, 1, 255, 33]);
    a.emit(
        Wave::builder("sample")
            .amplitude(0.1)
            .payload_bytes(small.clone())
            .build(),
    )
    .await
    .unwrap();
    let large = Wave::new_bytes("sample", bytes::Bytes::from(vec![255; 2048]));
    assert!(matches!(
        a.emit(large).await,
        Err(AetherError::CapacityExceeded)
    ));
    a.flush().await.unwrap();
    assert_eq!(rx.try_recv().unwrap().payload_bytes(), Some(&small));
    assert_eq!(a.stats().await.suppressed_waves, 0);
}

#[tokio::test(start_paused = true)]
async fn a_single_wave_can_displace_several_without_reordering_survivors() {
    let a = Aether::default();
    let mut rx = a.subscribe(&Channel::new("*")).await;
    for (name, strength, value) in [
        ("a", 0.35, "drop-1"),
        ("b", 0.2, "keep-1"),
        ("a", 0.3, "drop-2"),
        ("a", 0.55, "keep-2"),
        ("a", 0.9, "winner"),
    ] {
        a.emit(signal(name, strength, value)).await.unwrap();
    }
    a.flush().await.unwrap();
    assert_eq!(a.stats().await.suppressed_waves, 2);
    for expected in ["keep-1", "keep-2", "winner"] {
        assert_eq!(rx.try_recv().unwrap().payload(), expected);
    }
}
