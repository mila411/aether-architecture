use aether_core::{Aether, AetherConfig, AetherError, Wave, WaveStore};
use serde_json::json;
use std::fs;

fn persistent(dir: &tempfile::TempDir) -> AetherConfig {
    let key = dir.path().join("group.key");
    fs::write(&key, [7; 32]).unwrap();
    AetherConfig {
        persistence_enabled: true,
        wave_key_path: Some(key.display().to_string()),
        persistence_path: dir.path().join("db").display().to_string(),
        snapshot_interval: 0,
        ..Default::default()
    }
}

fn wave(amplitude: f64, value: &str) -> Wave {
    Wave::builder("secret.signal")
        .amplitude(amplitude)
        .payload(json!(value))
        .build()
}

#[tokio::test]
async fn suppression_precedes_journaling_and_recovery_filters_unread_records() {
    let dir = tempfile::tempdir().unwrap();
    let config = persistent(&dir);
    let a = Aether::try_new(config.clone()).unwrap();
    a.emit(wave(0.1, "never-published")).await.unwrap();
    a.emit(wave(0.4, "superseded-later")).await.unwrap();
    a.flush().await.unwrap();
    let records = a.recover_waves().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].payload(), "superseded-later");
    a.emit(wave(1.0, "last-value")).await.unwrap();
    a.flush().await.unwrap();
    let records = a.recover_waves().unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].payload(), "last-value");
    drop(a);
    // Let the background publisher close the sled handle.
    let store = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            match WaveStore::open(
                &config.persistence_path,
                config.wave_key_path.as_ref().unwrap(),
            ) {
                Ok(store) => return store,
                Err(AetherError::PersistenceError(_)) => {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await
                }
                Err(e) => panic!("unexpected error: {e}"),
            }
        }
    })
    .await
    .unwrap();
    let log = store.read_from(0).unwrap();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].payload(), "superseded-later");
    assert_eq!(log[1].payload(), "last-value");
    drop(store);
    let reopened = Aether::try_new(config).unwrap();
    let recovered = reopened.recover_waves().unwrap();
    assert_eq!(recovered.len(), 1);
    assert_eq!(recovered[0].payload(), "last-value");
}

#[test]
fn disk_records_hide_content_and_are_bound_to_the_index() {
    let dir = tempfile::tempdir().unwrap();
    let config = persistent(&dir);
    let path = &config.persistence_path;
    let key = config.wave_key_path.unwrap();
    let store = WaveStore::open(path, &key).unwrap();
    let first = store.append_wave(&wave(0.3, "private-payload")).unwrap();
    let second = store.append_wave(&wave(0.7, "newer-payload")).unwrap();
    store.flush().unwrap();
    drop(store);
    let wrong = dir.path().join("wrong.key");
    fs::write(&wrong, [8; 32]).unwrap();
    assert!(matches!(
        WaveStore::open(path, wrong),
        Err(AetherError::ProtectionFailed)
    ));
    let db = sled::open(path).unwrap();
    let log = db.open_tree("log").unwrap();
    let record = log.get(first.to_be_bytes()).unwrap().unwrap();
    for name in ["private-payload", "secret.signal"] {
        assert!(!record
            .windows(name.len())
            .any(|bytes| bytes == name.as_bytes()));
    }
    log.insert(second.to_be_bytes(), record).unwrap();
    db.flush().unwrap();
    drop(log);
    drop(db);
    assert!(matches!(
        WaveStore::open(path, key),
        Err(AetherError::ProtectionFailed)
    ));
}

#[tokio::test]
async fn snapshot_checkpoint_and_concurrent_publishers_preserve_distinct_records() {
    let dir = tempfile::tempdir().unwrap();
    let config = AetherConfig {
        snapshot_interval: 5,
        interference_window_ms: 0,
        ..persistent(&dir)
    };
    let a = Aether::try_new(config).unwrap();
    let jobs = (0..9).map(|n| {
        let publisher = a.clone();
        async move {
            publisher.emit(Wave::new("value", json!(n))).await.unwrap();
        }
    });
    futures::future::join_all(jobs).await;
    a.flush().await.unwrap();
    let recovered = a.recover_waves().unwrap();
    assert_eq!(recovered.len(), 4);
    let ids = recovered
        .iter()
        .map(Wave::id)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(ids.len(), 4);
}
