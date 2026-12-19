use aether_core::{Aether, AetherConfig, Channel, Vibrator};
use tokio::time::{timeout, Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AetherConfig {
        use_nats: true,
        nats_url: "tls://localhost:4223".to_string(),
        nats_tls_required: true,
        nats_mtls_ca_path: Some("./certs/ca.pem".to_string()),
        nats_mtls_client_cert_path: Some("./certs/client.pem".to_string()),
        nats_mtls_client_key_path: Some("./certs/client.key".to_string()),
        wave_key_path: Some("./certs/wave.key".to_owned()),
        trusted_sources: [(
            "tls-sender".to_string(),
            "./certs/tls-sender.pub".to_string(),
        )]
        .into(),
        ..AetherConfig::default()
    };
    let aether = Aether::try_new(config.clone())?;
    let publisher = Aether::try_new(AetherConfig {
        signing_key_path: Some("./certs/tls-sender.der".into()),
        ..config
    })?;

    let channel = Channel::new("tls.demo");
    let mut receiver = Vibrator::create("tls-receiver", &aether).await;
    receiver.try_resonate_on(channel.clone()).await?;

    let sender = Vibrator::create("tls-sender", &publisher).await;
    sender
        .emit_wave(channel.clone(), serde_json::json!({"msg": "tls-ok"}))
        .await?;

    publisher.flush().await?;
    let wave = timeout(Duration::from_secs(1), receiver.receive())
        .await?
        .ok_or_else(|| anyhow::anyhow!("no wave received"))?;

    println!("TLS OK: {}", wave.payload());

    Ok(())
}
