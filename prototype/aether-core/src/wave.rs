//! Wave - wave message propagating through the Aether layer

use crate::channel::Channel;
use bytes::Bytes;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Wave amplitude (represents importance)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Amplitude(f64);

impl Amplitude {
    pub fn new(value: f64) -> Self {
        Self(value.clamp(0.0, 1.0))
    }

    pub fn value(&self) -> f64 {
        self.0
    }

    /// Apply attenuation over time
    pub fn attenuate(&mut self, factor: f64) {
        self.0 *= factor.clamp(0.0, 1.0);
    }

    /// Amplify via resonance
    pub fn amplify(&mut self, factor: f64) {
        self.0 = (self.0 * factor).clamp(0.0, 1.0);
    }
}

impl Default for Amplitude {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Wave type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WaveType {
    /// Event notification
    Event,
    /// Command execution request
    Command,
    /// Query (read request)
    Query,
    /// Response
    Response,
    /// Broadcast
    Broadcast,
}

/// Wave message propagating through the Aether layer
#[derive(Clone, Serialize, Deserialize)]
pub struct Wave {
    /// Schema version
    #[serde(default = "default_schema_version")]
    schema_version: u16,
    /// Wave unique identifier
    id: Uuid,

    /// Wave type
    wave_type: WaveType,

    /// Channel (frequency)
    channel: Channel,

    /// Payload
    payload: serde_json::Value,

    /// Raw bytes payload (zero-copy)
    #[serde(skip_serializing_if = "Option::is_none")]
    payload_bytes: Option<Bytes>,

    /// Amplitude (importance)
    amplitude: Amplitude,

    /// Source vibrator ID
    source: Option<String>,

    /// Sent timestamp
    timestamp: DateTime<Utc>,

    /// Metadata
    #[serde(default)]
    metadata: serde_json::Value,

    // Local authorization is never a part of a wire or stored wave.
    #[serde(skip)]
    auth_token: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    decayed_at: Option<DateTime<Utc>>,

    /// Optional isolation between independent signals on one channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interference_key: Option<String>,

    /// Wave phase (radians)
    #[serde(default)]
    phase: f64,

    /// Propagation count (hop count)
    #[serde(default)]
    propagation_count: u32,
}

impl std::fmt::Debug for Wave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wave")
            .field("id", &self.id)
            .field("channel", &self.channel)
            .field("amplitude", &self.amplitude)
            .field("propagation_count", &self.propagation_count)
            .finish_non_exhaustive()
    }
}

const DEFAULT_MIN_AMPLITUDE: f64 = 0.01;

impl Wave {
    /// Create a new wave
    pub fn new(channel: impl Into<Channel>, payload: serde_json::Value) -> Self {
        Self::builder(channel).payload(payload).build()
    }

    /// Create a new wave with a raw bytes payload
    pub fn new_bytes(channel: impl Into<Channel>, payload: Bytes) -> Self {
        Self::builder(channel).payload_bytes(payload).build()
    }

    /// Build a wave using the builder pattern
    pub fn builder(channel: impl Into<Channel>) -> WaveBuilder {
        WaveBuilder::new(channel)
    }

    // Getter methods
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    pub fn wave_type(&self) -> &WaveType {
        &self.wave_type
    }

    pub fn schema_version(&self) -> u16 {
        self.schema_version
    }

    pub fn channel(&self) -> &Channel {
        &self.channel
    }

    pub fn payload(&self) -> &serde_json::Value {
        &self.payload
    }

    pub fn payload_bytes(&self) -> Option<&Bytes> {
        self.payload_bytes.as_ref()
    }

    pub fn auth_token(&self) -> Option<&str> {
        self.auth_token.as_deref()
    }

    pub fn set_auth_token(&mut self, token: impl Into<String>) {
        self.auth_token = Some(token.into());
    }

    pub(crate) fn clear_auth_token(&mut self) {
        self.auth_token = None;
    }

    pub(crate) fn set_source(&mut self, name: &str) {
        self.source = Some(name.to_owned());
    }

    pub fn phase(&self) -> f64 {
        self.phase
    }

    pub fn interference_key(&self) -> Option<&str> {
        self.interference_key.as_deref()
    }

    pub fn metadata(&self) -> &serde_json::Value {
        &self.metadata
    }

    pub fn amplitude(&self) -> &Amplitude {
        &self.amplitude
    }

    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    pub fn timestamp(&self) -> &DateTime<Utc> {
        &self.timestamp
    }

    pub fn propagation_count(&self) -> u32 {
        self.propagation_count
    }

    /// Schema compatibility check
    pub fn is_compatible(&self) -> bool {
        self.schema_version == current_schema_version()
    }

    /// Propagate the wave (increment hop count)
    pub fn propagate(&mut self) {
        self.propagate_with(0.95);
    }

    // A spatial transducer carries these two values on its physical
    // quadratures and restores them from a local observation.
    pub(crate) fn set_carrier(&mut self, amplitude: f64, phase: f64) {
        self.amplitude = Amplitude::new(amplitude);
        self.phase = phase.rem_euclid(std::f64::consts::TAU);
    }

    pub(crate) fn advance_hop(&mut self) {
        self.propagation_count = self.propagation_count.saturating_add(1);
    }

    pub(crate) fn propagate_with(&mut self, factor: f64) {
        self.advance_hop();
        self.attenuate(factor);
        self.phase = (self.phase + std::f64::consts::FRAC_PI_4).rem_euclid(std::f64::consts::TAU);
    }

    pub(crate) fn attenuate(&mut self, factor: f64) {
        self.amplitude.attenuate(factor);
    }

    /// Whether the wave is valid (amplitude above threshold)
    pub fn is_valid(&self) -> bool {
        self.is_valid_with_threshold(DEFAULT_MIN_AMPLITUDE)
    }

    /// Whether the wave is valid (amplitude above a custom threshold)
    pub fn is_valid_with_threshold(&self, min_amplitude: f64) -> bool {
        self.amplitude.value() > min_amplitude
    }

    /// Apply only the elapsed time since the last observation.
    pub fn apply_time_decay(&mut self) {
        self.decay_at(Utc::now(), 60_000);
    }

    pub(crate) fn decay_origin(&self) -> DateTime<Utc> {
        self.decayed_at.unwrap_or(self.timestamp)
    }

    /// A transducer has measured a new amplitude at this instant. A later
    /// policy hop should charge only the time since that measurement.
    pub(crate) fn measured_at(&mut self, now: DateTime<Utc>) {
        if now > self.decay_origin() {
            self.decayed_at = Some(now);
        }
    }

    pub(crate) fn decay_at(&mut self, now: DateTime<Utc>, tau_ms: u64) {
        let origin = self.decay_origin();
        if now > origin {
            self.amplitude.attenuate(decay_factor(origin, now, tau_ms));
            self.decayed_at = Some(now);
        }
    }
}

pub(crate) fn decay_factor(origin: DateTime<Utc>, now: DateTime<Utc>, tau_ms: u64) -> f64 {
    let elapsed = (now - origin).to_std().unwrap_or_default().as_secs_f64();
    (-elapsed * 1000.0 / tau_ms as f64).exp()
}

/// Wave builder
pub struct WaveBuilder {
    channel: Channel,
    payload: Option<serde_json::Value>,
    payload_bytes: Option<Bytes>,
    wave_type: WaveType,
    amplitude: Amplitude,
    source: Option<String>,
    metadata: serde_json::Value,
    schema_version: u16,
    phase: f64,
    timestamp: Option<DateTime<Utc>>,
    interference_key: Option<String>,
}

impl WaveBuilder {
    pub fn new(channel: impl Into<Channel>) -> Self {
        Self {
            channel: channel.into(),
            payload: None,
            payload_bytes: None,
            wave_type: WaveType::Event,
            amplitude: Amplitude::default(),
            source: None,
            metadata: serde_json::json!({}),
            schema_version: current_schema_version(),
            phase: 0.0,
            timestamp: None,
            interference_key: None,
        }
    }

    pub fn payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }

    pub fn payload_bytes(mut self, payload: Bytes) -> Self {
        self.payload_bytes = Some(payload);
        self
    }

    pub fn wave_type(mut self, wave_type: WaveType) -> Self {
        self.wave_type = wave_type;
        self
    }

    pub fn amplitude(mut self, amplitude: f64) -> Self {
        self.amplitude = Amplitude::new(amplitude);
        self
    }

    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn phase(mut self, radians: f64) -> Self {
        self.phase = radians;
        self
    }

    pub fn timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    pub fn interference_key(mut self, key: impl Into<String>) -> Self {
        self.interference_key = Some(key.into());
        self
    }

    pub fn schema_version(mut self, version: u16) -> Self {
        self.schema_version = version;
        self
    }

    pub fn build(self) -> Wave {
        Wave {
            schema_version: self.schema_version,
            id: Uuid::new_v4(),
            wave_type: self.wave_type,
            channel: self.channel,
            payload: self.payload.unwrap_or_else(|| {
                if self.payload_bytes.is_some() {
                    serde_json::Value::Null
                } else {
                    serde_json::json!({})
                }
            }),
            payload_bytes: self.payload_bytes,
            amplitude: self.amplitude,
            source: self.source,
            timestamp: self.timestamp.unwrap_or_else(Utc::now),
            metadata: self.metadata,
            phase: self.phase,
            interference_key: self.interference_key,
            auth_token: None,
            decayed_at: None,
            propagation_count: 0,
        }
    }
}

fn current_schema_version() -> u16 {
    1
}

fn default_schema_version() -> u16 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_observation_matches_one_elapsed_interval() {
        let mut wave = Wave::builder("time").build();
        let start = *wave.timestamp();
        for seconds in [1, 2, 2, 1, 4] {
            wave.decay_at(start + chrono::TimeDelta::seconds(seconds), 4000);
        }
        assert!((wave.amplitude().value() - 1.0 / std::f64::consts::E).abs() < 1e-12);
    }

    #[test]
    fn test_wave_creation() {
        let wave = Wave::new("test.channel", serde_json::json!({"key": "value"}));
        assert_eq!(wave.channel().name(), "test.channel");
        assert!(wave.is_valid());
    }

    #[test]
    fn test_wave_propagation() {
        let mut wave = Wave::new("test", serde_json::json!({}));
        let initial_amplitude = wave.amplitude().value();

        wave.propagate();

        assert_eq!(wave.propagation_count(), 1);
        assert!(wave.amplitude().value() < initial_amplitude);
    }

    #[test]
    fn test_amplitude_attenuation() {
        let mut amplitude = Amplitude::new(1.0);
        amplitude.attenuate(0.5);
        assert_eq!(amplitude.value(), 0.5);
    }

    #[test]
    fn test_wave_builder() {
        let wave = Wave::builder("test.channel")
            .payload(serde_json::json!({"data": "test"}))
            .wave_type(WaveType::Command)
            .amplitude(0.8)
            .source("service-1")
            .build();

        assert_eq!(wave.channel().name(), "test.channel");
        assert_eq!(wave.wave_type(), &WaveType::Command);
        assert_eq!(wave.source(), Some("service-1"));
    }
}
