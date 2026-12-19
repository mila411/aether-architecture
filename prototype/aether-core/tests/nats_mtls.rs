//! Opt-in localhost smoke test. Creates a disposable CA, private NATS server
//! and client identities, and cleans them up even when an assertion fails.

use aether_core::{Aether, AetherConfig, Channel, Wave};
use async_nats::ConnectOptions;
use futures::StreamExt;
use std::{
    net::TcpListener,
    path::Path,
    process::{Child, Command, Stdio},
};
use tokio::time::{sleep, timeout, Duration};

struct Broker(Child);

impl Drop for Broker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::test]
#[ignore = "requires nats-server, OpenSSL and loopback sockets"]
async fn protected_broadcast_between_independent_clients() -> anyhow::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let temp = tempfile::tempdir()?;
    let certs = temp.path().join("certs");
    let status = Command::new("bash")
        .arg(root.join("scripts/gen_tls_certs.sh"))
        .arg(&certs)
        .status()?;
    anyhow::ensure!(status.success());
    let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    let settings = std::fs::read_to_string(root.join("config/nats-tls.conf"))?
        .replace("127.0.0.1:4223", &addr.to_string());
    std::fs::write(temp.path().join("broker.conf"), settings)?;
    let mut server = Broker(
        Command::new("nats-server")
            .args(["-c", "broker.conf"])
            .current_dir(temp.path())
            .stdout(Stdio::null())
            .spawn()?,
    );
    let url = format!("tls://localhost:{}", addr.port());
    let ca = certs.join("ca.pem");
    let client = certs.join("client.pem");
    let client_key = certs.join("client.key");
    let options = || {
        ConnectOptions::new()
            .require_tls(true)
            .add_root_certificates(ca.clone())
    };
    let observer = timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(nats) = options()
                .add_client_certificate(client.clone(), client_key.clone())
                .connect(url.as_str())
                .await
            {
                return nats;
            }
            assert!(
                server.0.try_wait().unwrap().is_none(),
                "local broker exited"
            );
            sleep(Duration::from_millis(50)).await;
        }
    })
    .await?;
    // The broker must also enforce the client certificate.
    assert!(
        timeout(Duration::from_secs(3), options().connect(url.as_str()))
            .await?
            .is_err()
    );

    let config = AetherConfig {
        use_nats: true,
        nats_url: url,
        nats_mtls_ca_path: Some(ca.display().to_string()),
        nats_mtls_client_cert_path: Some(client.display().to_string()),
        nats_mtls_client_key_path: Some(client_key.display().to_string()),
        wave_key_path: Some(certs.join("wave.key").display().to_string()),
        trusted_sources: ["service-alpha", "service-beta"]
            .map(|name| {
                (
                    name.to_owned(),
                    certs.join(format!("{name}.pub")).display().to_string(),
                )
            })
            .into(),
        signing_key_path: Some(certs.join("service-alpha.der").display().to_string()),
        interference_window_ms: 100,
        ..Default::default()
    };
    let listener = Aether::try_new(AetherConfig {
        signing_key_path: None,
        ..config.clone()
    })?;
    let mut exact = listener
        .try_subscribe(&Channel::new("room.reading"))
        .await?;
    let mut wildcard = listener.try_subscribe(&Channel::new("room.*")).await?;
    let mut raw = observer.subscribe("aether.v1.waves").await?;
    observer.flush().await?;

    let publisher = Aether::try_new(config.clone())?;
    let wave = |amplitude, value| {
        Wave::builder("room.reading")
            .source("service-alpha")
            .amplitude(amplitude)
            .payload(serde_json::json!(value))
            .build()
    };
    assert!(listener.emit(wave(1.0, "read-only")).await.is_err());
    assert!(publisher
        .emit(Wave::builder("room.reading").source("service-beta").build())
        .await
        .is_err());
    publisher.emit(wave(0.1, "suppressed-value")).await?;
    publisher.emit(wave(0.9, "visible-value")).await?;
    publisher.flush().await?;
    let wait = Duration::from_secs(3);
    let frame = timeout(wait, raw.next()).await?.unwrap().payload;
    assert!(!frame
        .windows("room.reading".len())
        .any(|s| s == b"room.reading"));
    assert!(!frame
        .windows("visible-value".len())
        .any(|s| s == b"visible-value"));
    let received = timeout(wait, exact.recv()).await??;
    assert_eq!(received.payload(), "visible-value");
    assert_eq!(timeout(wait, wildcard.recv()).await??.id(), received.id());
    assert_eq!(publisher.stats().await.suppressed_waves, 1);
    assert_eq!(listener.stats().await.received_waves, 1);

    // Replay and invalid envelopes must not reach either subscriber.
    observer.publish("aether.v1.waves", frame).await?;
    observer
        .publish("aether.v1.waves", "invalid".into())
        .await?;
    let wrong_path = temp.path().join("other.key");
    std::fs::write(&wrong_path, [9; 32])?;
    let other = Aether::try_new(AetherConfig {
        wave_key_path: Some(wrong_path.display().to_string()),
        interference_window_ms: 0,
        ..config.clone()
    })?;
    other.emit(wave(1.0, "wrong-key")).await?;
    other.flush().await?;
    timeout(wait, async {
        while listener.stats().await.rejected_frames < 2 {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await?;
    assert_eq!(listener.stats().await.replayed_frames, 1);

    // Independent publishers cannot share an outgoing window. The receiving
    // medium must still capture a stronger arrival before local fan-out.
    let immediate = AetherConfig {
        interference_window_ms: 0,
        ..config
    };
    let first = Aether::try_new(immediate.clone())?;
    let second = Aether::try_new(AetherConfig {
        signing_key_path: Some(certs.join("service-beta.der").display().to_string()),
        ..immediate
    })?;
    let _first_ready = first.try_subscribe(&Channel::new("unused")).await?;
    let _second_ready = second.try_subscribe(&Channel::new("unused")).await?;
    first.emit(wave(0.1, "from-first")).await?;
    first.flush().await?;
    second
        .emit(
            Wave::builder("room.reading")
                .source("service-beta")
                .payload(serde_json::json!("from-second"))
                .build(),
        )
        .await?;
    second.flush().await?;
    assert_eq!(timeout(wait, exact.recv()).await??.payload(), "from-second");
    assert_eq!(listener.stats().await.suppressed_waves, 1);
    assert!(exact.try_recv().is_err());
    Ok(())
}
