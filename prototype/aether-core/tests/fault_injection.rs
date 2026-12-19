use aether_core::{Aether, AetherConfig, Channel, Wave};

#[tokio::test]
async fn reject_oversized_payload() {
    let aether = Aether::new(AetherConfig {
        use_nats: false,
        max_payload_bytes: 8,
        ..AetherConfig::default()
    });

    let wave = Wave::builder(Channel::new("test.payload"))
        .payload(serde_json::json!({"data": "this-is-too-large"}))
        .build();

    let result = aether.emit(wave).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn reject_invalid_wave_fields_and_reserved_metadata() {
    let a = Aether::default();
    for name in ["", ".a", "a..b", "a.", "*", "a.*", "a.bc*", "a.>", "a b"] {
        assert!(a.emit(Wave::builder(name).build()).await.is_err());
    }
    assert!(a.try_subscribe(&Channel::new("a..*")).await.is_err());
    for wave in [
        Wave::builder("a").schema_version(2).build(),
        Wave::builder("a").amplitude(f64::NAN).build(),
        Wave::builder("a").phase(f64::INFINITY).build(),
        Wave::builder("a")
            .timestamp(chrono::Utc::now() + chrono::TimeDelta::minutes(1))
            .build(),
        Wave::builder("a")
            .metadata(serde_json::json!({"auth_token":"forbidden"}))
            .build(),
        Wave::builder("a")
            .payload_bytes(bytes::Bytes::from_static(b"a"))
            .payload(serde_json::json!(1))
            .build(),
    ] {
        assert!(a.emit(wave).await.is_err());
    }
    assert_eq!(a.stats().await.total_waves, 0);
}

#[test]
fn invalid_security_or_physics_settings_fail_closed() {
    for config in [
        AetherConfig {
            channel_buffer_size: 0,
            ..Default::default()
        },
        AetherConfig {
            capture_ratio: 1.0,
            ..Default::default()
        },
        AetherConfig {
            attenuation_factor: f64::NAN,
            ..Default::default()
        },
        AetherConfig {
            use_nats: true,
            ..Default::default()
        },
        AetherConfig {
            persistence_enabled: true,
            ..Default::default()
        },
        AetherConfig {
            use_nats: true,
            nats_tls_required: false,
            nats_url: "nats://localhost:4222".into(),
            ..Default::default()
        },
    ] {
        assert!(Aether::try_new(config).is_err());
    }
    let key = tempfile::NamedTempFile::new().unwrap();
    assert!(Aether::try_new(AetherConfig {
        wave_key_path: Some(key.path().display().to_string()),
        ..Default::default()
    })
    .is_err());
}

#[tokio::test]
async fn tokens_are_local_and_source_policy_is_enforced() {
    let token = "unique-local-capability";
    let policy = AetherConfig {
        allowed_sources: vec!["allowed".into()],
        auth_token: Some(token.into()),
        ..Default::default()
    };
    assert!(!format!("{policy:?}").contains(token));
    let a = Aether::new(policy);
    let mut rx = a.subscribe(&Channel::new("a")).await;
    let mut wave = Wave::builder("a").source("allowed").build();
    assert!(a.emit(wave.clone()).await.is_err());
    wave.set_auth_token(token);
    assert!(!format!("{wave:?}").contains(token));
    assert!(!serde_json::to_string(&wave).unwrap().contains(token));
    let mut other = Wave::builder("a").source("other").build();
    other.set_auth_token(token);
    assert!(a.emit(other).await.is_err());
    a.emit(wave).await.unwrap();
    a.flush().await.unwrap();
    assert!(rx.try_recv().unwrap().auth_token().is_none());
}
