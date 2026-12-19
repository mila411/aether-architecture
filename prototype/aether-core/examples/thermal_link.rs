//! A load reading crosses a dissipative sheet. A later refresh reaches a
//! second station that joined after the first pulse became unreadable.
//! cargo run -p aether-core --example thermal_link
//! cargo run -p aether-core --example thermal_link -- --loopback
use aether_core::{
    spatial::{Dissipation, ElasticSheet, Material},
    Aether, AetherConfig, Channel, SpatialAether, Vibrator, Wave,
};
use anyhow::{anyhow, ensure, Result};
use serde_json::json;
use std::time::Duration;
use tokio::time::timeout;

const INPUT: &str = "telemetry.load";
const OUTPUT: &str = "observations.load";
const PROBE: [f64; 2] = [6., 3.];
const WAIT: Duration = Duration::from_secs(4);

struct Services {
    alpha: Aether,
    ingress: Aether,
    beta: Aether,
    dashboard: Aether,
}

impl Services {
    fn local() -> Result<Self> {
        // Keep the regular transport's extra decay out of this experiment.
        let local = || {
            Aether::try_new(AetherConfig {
                enable_physics: false,
                ..Default::default()
            })
        };
        let alpha = local()?;
        let beta = local()?;
        Ok(Self {
            ingress: alpha.clone(),
            dashboard: beta.clone(),
            alpha,
            beta,
        })
    }

    async fn run(self) -> Result<()> {
        let mut input = self.ingress.try_subscribe(&Channel::new(INPUT)).await?;
        let mut output = self.dashboard.try_subscribe(&Channel::new(OUTPUT)).await?;
        let publisher = Vibrator::create("service-alpha", &self.alpha).await;
        let reporter = Vibrator::create("service-beta", &self.beta).await;
        let material = Dissipation {
            shear_viscosity: 0.48,
            bulk_viscosity: 0.336,
            optical_viscosity: 0.10,
            optical_relaxation_time: 0.,
            absorption_rate: 0.45,
            specific_heat: 1.3,
            conductivity: 0.23,
        };
        let sheet = ElasticSheet::<1>::uniform(9, 7, Material::REFERENCE, 0.08)
            .and_then(|s| s.with_dissipation(material))
            .map_err(|e| anyhow!(e))?;
        let mut air = SpatialAether::new(
            sheet,
            AetherConfig {
                allowed_sources: vec!["service-alpha".into()],
                ..Default::default()
            },
            0.65,
        )?
        .with_material_attenuation();
        let mut early = air.station(PROBE, "telemetry.*")?;
        let mut late = None;
        println!(
            "load,first_tick,late_decoded,temperature_rise,quiet_tick,removed_energy,stored_heat"
        );
        for load in [42, 63] {
            let event = Wave::new(INPUT, json!({"load":load}));
            let id = *event.id();
            publisher.emit(event).await?;
            self.alpha.flush().await?;
            let incoming = timeout(WAIT, input.recv()).await??;
            ensure!(incoming.id() == &id && incoming.source() == Some("service-alpha"));
            ensure!(air.emit_at([3., 3.], incoming)?);
            let mut reading = None;
            let mut heard_late = false;
            let mut reclaimed = None;
            for i in 1..=650 {
                air.advance()?;
                if reading.is_none() {
                    if let Some(sample) = early.try_recv(&air)? {
                        ensure!(sample.wave.id() == &id && sample.wave.propagation_count() == 2);
                        ensure!(
                            sample.wave.payload()["load"] == load && sample.temperature_rise > 0.
                        );
                        // The reporter attests to its own measurement. Keep the original
                        // identity as provenance, and publish under a distinct channel.
                        let observation = json!({
                            "origin_id": id,
                            "origin": sample.wave.source(),
                            "load": sample.wave.payload()["load"],
                            "tick": sample.tick,
                            "temperature_rise": sample.temperature_rise,
                            "level": sample.level,
                        });
                        reporter.emit_wave(OUTPUT, observation).await?;
                        self.beta.flush().await?;
                        let report = timeout(WAIT, output.recv()).await??;
                        ensure!(report.source() == Some("service-beta") && report.id() != &id);
                        ensure!(report.payload()["origin_id"] == id.to_string());
                        ensure!(
                            report.payload()["load"] == load
                                && report.payload()["tick"] == sample.tick
                        );
                        reading = Some((sample.tick, sample.temperature_rise));
                    }
                }
                if i == 150 && late.is_none() {
                    // This node did not exist until t = 12.
                    late = Some(air.station(PROBE, INPUT)?);
                }
                if !heard_late {
                    if let Some(rx) = &mut late {
                        if let Some(r) = rx.try_recv(&air)? {
                            ensure!(r.wave.id() == &id && r.wave.payload()["load"] == load);
                            heard_late = true;
                        }
                    }
                }
                if let Some(energy) = air.reclaim_if_quiet()? {
                    reclaimed = Some(energy);
                    break;
                }
            }
            let (tick, rise) = reading.ok_or_else(|| anyhow!("no decoded measurement"))?;
            let residue = reclaimed.ok_or_else(|| anyhow!("medium still occupied"))?;
            ensure!(late.is_some() && heard_late == (load == 63));
            println!(
                "{load},{},{heard_late},{:.9},{},{:.3e},{:.9}",
                tick,
                rise,
                air.sheet().tick(),
                residue,
                air.sheet().balance().thermal
            );
        }
        Ok(())
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => Services::local()?.run().await,
        [flag] if flag == "--loopback" => loopback::run().await,
        _ => anyhow::bail!("thermal_link [--loopback]"),
    }
}

// Only the optional loopback run requires OpenSSL and a local nats-server.
// Use the repository's development certificate script in a disposable directory.
mod loopback {
    use super::*;
    use std::{
        net::TcpListener,
        path::Path,
        process::{Child, Command, Stdio},
    };
    use tokio::time::sleep;

    struct Broker(Child);
    impl Drop for Broker {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    pub async fn run() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let temp = tempfile::tempdir()?;
        let certs = temp.path().join("certs");
        let status = Command::new("bash")
            .arg(root.join("scripts/gen_tls_certs.sh"))
            .arg(&certs)
            .stdout(Stdio::null())
            .status()?;
        ensure!(status.success(), "failed to generate temporary credentials");
        let addr = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
        let settings = std::fs::read_to_string(root.join("config/nats-tls.conf"))?;
        ensure!(settings.contains("127.0.0.1:4223"));
        std::fs::write(
            temp.path().join("broker.conf"),
            settings.replace("127.0.0.1:4223", &addr.to_string()),
        )?;
        let mut broker = Broker(
            Command::new("nats-server")
                .args(["-c", "broker.conf"])
                .current_dir(temp.path())
                .stdout(Stdio::null())
                .spawn()?,
        );
        let url = format!("tls://localhost:{}", addr.port());
        let path = |name: &str| certs.join(name).display().to_string();
        let config = AetherConfig {
            enable_physics: false,
            use_nats: true,
            nats_url: url,
            nats_mtls_ca_path: Some(path("ca.pem")),
            nats_mtls_client_cert_path: Some(path("client.pem")),
            nats_mtls_client_key_path: Some(path("client.key")),
            wave_key_path: Some(path("wave.key")),
            trusted_sources: ["service-alpha", "service-beta"]
                .map(|who| (who.to_string(), path(&format!("{who}.pub"))))
                .into(),
            ..Default::default()
        };
        let make = |name: Option<&str>| {
            Aether::try_new(AetherConfig {
                signing_key_path: name.map(|who| path(&format!("{who}.der"))),
                ..config.clone()
            })
        };
        // Wait for a live TLS subscription before emitting the first frame.
        let ingress = make(None)?;
        let _ready = timeout(WAIT, async {
            loop {
                ensure!(broker.0.try_wait()?.is_none(), "loopback broker exited");
                match ingress.try_subscribe(&Channel::new("ready")).await {
                    Ok(rx) => return Ok::<_, anyhow::Error>(rx),
                    Err(_) => sleep(Duration::from_millis(40)).await,
                }
            }
        })
        .await??;
        Services {
            alpha: make(Some("service-alpha"))?,
            ingress,
            beta: make(Some("service-beta"))?,
            dashboard: make(None)?,
        }
        .run()
        .await
    }
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn a_late_service_observes_the_refresh() {
        super::Services::local().unwrap().run().await.unwrap();
    }

    #[tokio::test]
    #[ignore = "requires loopback NATS and OpenSSL"]
    async fn independent_clients_exchange_measurements_over_loopback() {
        super::loopback::run().await.unwrap();
    }
}
