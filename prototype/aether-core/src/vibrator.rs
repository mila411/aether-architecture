//! Vibrator - a vibrating entity on the Aether layer (microservice)

use crate::{aether::Aether, channel::Channel, wave::Wave, AetherError, Result, Subscription};
use bytes::Bytes;
use tokio::sync::broadcast::error::RecvError;
use tracing::{debug, info};

/// Vibrator configuration
#[derive(Clone)]
pub struct VibratorConfig {
    /// Vibrator name
    pub name: String,

    /// Channels to resonate with automatically
    pub resonant_channels: Vec<Channel>,

    /// Auth token for wave authentication
    pub auth_token: Option<String>,

    /// Noise floor (waves below this amplitude are ignored)
    pub noise_floor: f64,
}

impl VibratorConfig {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            resonant_channels: Vec::new(),
            auth_token: None,
            noise_floor: 0.01,
        }
    }

    pub fn with_channels(mut self, channels: Vec<Channel>) -> Self {
        self.resonant_channels = channels;
        self
    }

    pub fn with_auth_token(mut self, token: Option<String>) -> Self {
        self.auth_token = token;
        self
    }

    pub fn with_noise_floor(mut self, noise_floor: f64) -> Self {
        self.noise_floor = noise_floor;
        self
    }
}

/// Vibrator - a service that vibrates on the Aether layer
///
/// Each microservice operates as a vibrator,
/// resonates at specific frequencies (channels) to receive messages,
/// and emits waves to send messages.
pub struct Vibrator {
    /// Vibrator configuration
    config: VibratorConfig,

    /// Reference to the Aether layer
    aether: Aether,

    /// Receivers for resonant channels
    receivers: Vec<(Channel, Subscription)>,
    cursor: usize,
}

/// Lightweight emitter handle for concurrent tasks
#[derive(Clone)]
pub struct VibratorEmitter {
    name: String,
    aether: Aether,
    auth_token: Option<String>,
}

impl Drop for Vibrator {
    fn drop(&mut self) {
        self.aether.vibrator_count(false);
    }
}

impl Vibrator {
    /// Create a new vibrator
    pub async fn new(config: VibratorConfig, aether: &Aether) -> Self {
        Self::try_new(config, aether)
            .await
            .expect("invalid vibrator or subscription")
    }

    pub async fn try_new(config: VibratorConfig, aether: &Aether) -> Result<Self> {
        if !(0.0..=1.0).contains(&config.noise_floor)
            || config.name.is_empty()
            || config.name.len() > 256
            || config.name.contains(char::is_control)
        {
            return Err(AetherError::InvalidVibrator(
                "invalid name or noise floor".into(),
            ));
        }
        info!("Initializing vibrator {}...", config.name);
        aether.vibrator_count(true);

        let mut vibrator = Self {
            config,
            aether: aether.clone(),
            receivers: Vec::new(),
            cursor: 0,
        };

        // Set initial resonant channels
        let channels = vibrator.config.resonant_channels.clone();
        for channel in channels {
            vibrator.try_resonate_on(channel).await?;
        }

        Ok(vibrator)
    }

    /// Simple constructor
    pub async fn create(name: impl Into<String>, aether: &Aether) -> Self {
        Self::new(VibratorConfig::new(name), aether).await
    }

    /// Start resonating on a specific channel (start listening)
    pub async fn resonate_on(&mut self, channel: Channel) {
        self.try_resonate_on(channel)
            .await
            .expect("Aether subscription failed")
    }

    pub async fn try_resonate_on(&mut self, channel: Channel) -> Result<()> {
        if self.receivers.iter().any(|(ch, _)| ch == &channel) {
            return Ok(());
        }
        debug!(
            "Vibrator {} started resonating on channel {}",
            self.config.name, channel
        );

        let receiver = self.aether.try_subscribe(&channel).await?;
        self.receivers.push((channel, receiver));
        Ok(())
    }

    /// Resonates on multiple channels
    pub async fn resonate_on_many(&mut self, channels: Vec<Channel>) {
        for channel in channels {
            self.resonate_on(channel).await;
        }
    }

    /// Resonate on a frequency hopping set derived from a base channel
    pub async fn resonate_hopping(&mut self, base: Channel, hop_count: u16) {
        let hop_channels = base.hop_set(hop_count);
        self.resonate_on_many(hop_channels).await;
    }

    /// Emit a wave (send a message)
    pub async fn emit(&self, mut wave: Wave) -> Result<()> {
        wave.set_source(&self.config.name);
        if let Some(token) = &self.config.auth_token {
            wave.set_auth_token(token.clone());
        }
        debug!("Vibrator {} emitted wave {}", self.config.name, wave.id());
        self.aether.emit(wave).await
    }

    /// Build and emit a wave
    pub async fn emit_wave(
        &self,
        channel: impl Into<Channel>,
        payload: serde_json::Value,
    ) -> Result<()> {
        self.emit(Wave::new(channel, payload)).await
    }

    /// Build and emit a frequency-hopped wave
    pub async fn emit_hopping_wave(
        &self,
        base_channel: impl Into<Channel>,
        hop_index: u16,
        hop_count: u16,
        payload: serde_json::Value,
    ) -> Result<()> {
        let channel = base_channel.into().hop(hop_index, hop_count);
        self.emit_wave(channel, payload).await
    }

    /// Build and emit a time-synchronized frequency-hopped wave
    pub async fn emit_time_hopping_wave(
        &self,
        base_channel: impl Into<Channel>,
        hop_count: u16,
        hop_interval_ms: u64,
        payload: serde_json::Value,
    ) -> Result<()> {
        let base = base_channel.into();
        let channel = base.hop_now(hop_count, hop_interval_ms);
        self.emit_wave(channel, payload).await
    }

    /// Build and emit a wave with raw bytes payload
    pub async fn emit_bytes(&self, channel: impl Into<Channel>, payload: Bytes) -> Result<()> {
        self.emit(Wave::new_bytes(channel, payload)).await
    }

    /// Create a lightweight emitter handle for concurrent tasks
    pub fn emitter(&self) -> VibratorEmitter {
        VibratorEmitter {
            name: self.config.name.clone(),
            aether: self.aether.clone(),
            auth_token: self.config.auth_token.clone(),
        }
    }

    /// Wait on all receivers. Rotate the first polled receiver so a busy
    /// frequency cannot starve the others. Ignore overlapping pattern copies.
    pub async fn receive(&mut self) -> Option<Wave> {
        while !self.receivers.is_empty() {
            let (result, index) = {
                let mut waits: Vec<_> = self
                    .receivers
                    .iter_mut()
                    .map(|(_, rx)| Box::pin(rx.recv()))
                    .collect();
                waits.rotate_left(self.cursor);
                let (result, offset, _) = futures::future::select_all(waits).await;
                (result, (self.cursor + offset) % self.receivers.len())
            };
            self.cursor = (index + 1) % self.receivers.len();
            match result {
                Ok(wave)
                    if self.accepts(&wave)
                        && !self.receivers[..index]
                            .iter()
                            .any(|(ch, _)| wave.channel().matches(ch)) =>
                {
                    return Some(wave)
                }
                Ok(_) => {}
                Err(RecvError::Lagged(skipped)) => {
                    metrics::counter!("aether_lagged_total").increment(skipped);
                }
                Err(RecvError::Closed) => {
                    self.receivers.remove(index);
                    self.cursor = 0;
                }
            }
        }
        None
    }

    fn accepts(&self, wave: &Wave) -> bool {
        wave.source() != Some(self.config.name.as_str())
            && wave.amplitude().value() >= self.config.noise_floor
    }

    /// Receive only from a specific subscribed channel or pattern.
    pub async fn receive_from(&mut self, channel: &Channel) -> Option<Wave> {
        let index = self.receivers.iter().position(|(ch, _)| ch == channel)?;
        loop {
            match self.receivers[index].1.recv().await {
                Ok(wave) if self.accepts(&wave) => return Some(wave),
                Ok(_) => {}
                Err(RecvError::Lagged(skipped)) => {
                    metrics::counter!("aether_lagged_total").increment(skipped);
                }
                Err(RecvError::Closed) => {
                    self.receivers.remove(index);
                    self.cursor = 0;
                    return None;
                }
            }
        }
    }

    /// Get vibrator name
    pub fn name(&self) -> &str {
        &self.config.name
    }

    /// Get list of resonant channels
    pub fn resonant_channels(&self) -> Vec<Channel> {
        self.receivers.iter().map(|(ch, _)| ch.clone()).collect()
    }
}

impl VibratorEmitter {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub async fn emit(&self, wave: Wave) -> Result<()> {
        let mut wave = wave;
        wave.set_source(&self.name);
        if let Some(token) = &self.auth_token {
            wave.set_auth_token(token.clone());
        }
        self.aether.emit(wave).await
    }

    pub async fn emit_wave(
        &self,
        channel: impl Into<Channel>,
        payload: serde_json::Value,
    ) -> Result<()> {
        self.emit(Wave::new(channel, payload)).await
    }

    pub async fn emit_hopping_wave(
        &self,
        base_channel: impl Into<Channel>,
        hop_index: u16,
        hop_count: u16,
        payload: serde_json::Value,
    ) -> Result<()> {
        let channel = base_channel.into().hop(hop_index, hop_count);
        self.emit_wave(channel, payload).await
    }

    pub async fn emit_time_hopping_wave(
        &self,
        base_channel: impl Into<Channel>,
        hop_count: u16,
        hop_interval_ms: u64,
        payload: serde_json::Value,
    ) -> Result<()> {
        let base = base_channel.into();
        let channel = base.hop_now(hop_count, hop_interval_ms);
        self.emit_wave(channel, payload).await
    }

    pub async fn emit_bytes(&self, channel: impl Into<Channel>, payload: Bytes) -> Result<()> {
        self.emit(Wave::new_bytes(channel, payload)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aether::AetherConfig;
    use tokio::time::{timeout, Duration};

    fn test_aether() -> Aether {
        Aether::new(AetherConfig {
            use_nats: false,
            ..AetherConfig::default()
        })
    }

    #[tokio::test]
    async fn test_vibrator_creation() {
        let aether = test_aether();
        let config = VibratorConfig::new("test-vibrator");
        let vibrator = Vibrator::new(config, &aether).await;

        assert_eq!(vibrator.name(), "test-vibrator");
    }

    #[tokio::test]
    async fn test_vibrator_emit_and_receive() {
        let aether = test_aether();
        let channel = Channel::new("test.communication");

        let mut vibrator1 = Vibrator::create("vibrator-1", &aether).await;
        let mut vibrator2 = Vibrator::create("vibrator-2", &aether).await;

        vibrator1.resonate_on(channel.clone()).await;
        vibrator2.resonate_on(channel.clone()).await;

        // vibrator1 sends
        vibrator1
            .emit_wave(channel.clone(), serde_json::json!({"msg": "hello"}))
            .await
            .unwrap();

        // Wait briefly
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // vibrator2 receives
        let wave = vibrator2.receive_from(&channel).await;
        assert!(wave.is_some());
    }

    #[tokio::test]
    async fn test_vibrator_noise_floor_filters_low_amplitude() {
        let aether = test_aether();
        let channel = Channel::new("noise.floor");

        let mut receiver = Vibrator::new(
            VibratorConfig::new("receiver").with_noise_floor(0.5),
            &aether,
        )
        .await;
        let sender = Vibrator::create("sender", &aether).await;

        receiver.resonate_on(channel.clone()).await;

        let low_wave = Wave::builder(channel.clone())
            .payload(serde_json::json!({"msg": "low"}))
            .amplitude(0.1)
            .build();

        sender.emit(low_wave).await.unwrap();

        let result = timeout(Duration::from_millis(50), receiver.receive()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_vibrator_time_hopping_emit_is_received() {
        let aether = test_aether();
        let base = Channel::new("orders");
        let hop_count = 4;
        let hop_interval_ms = 50;

        let mut receiver = Vibrator::create("receiver", &aether).await;
        receiver.resonate_hopping(base.clone(), hop_count).await;

        let sender = Vibrator::create("sender", &aether).await;
        sender
            .emit_time_hopping_wave(
                base.clone(),
                hop_count,
                hop_interval_ms,
                serde_json::json!({"msg": "hop"}),
            )
            .await
            .unwrap();

        let wave = timeout(Duration::from_millis(100), receiver.receive())
            .await
            .ok()
            .flatten();

        assert!(wave.is_some());
        let wave = wave.unwrap();
        let hops = base.hop_set(hop_count);
        assert!(hops.iter().any(|h| h.name() == wave.channel().name()));
    }
}
