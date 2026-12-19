//! Validation shared by publishers, receivers and journal recovery.

use crate::{AetherError, Result, Wave};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{collections::HashMap, fmt, time::Duration};

#[derive(Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AetherConfig {
    pub channel_buffer_size: usize,
    /// Maximum total staged ciphertext per interference field.
    pub max_pending_bytes: usize,
    pub max_propagation: u32,
    pub attenuation_factor: f64,
    pub min_amplitude: f64,
    pub enable_physics: bool,
    /// Exponential time constant, in milliseconds.
    pub decay_time_ms: u64,
    pub max_age_ms: u64,
    pub clock_skew_ms: u64,
    pub interference_window_ms: u64,
    pub capture_ratio: f64,
    pub capture_unread: bool,
    pub replay_capacity: usize,
    pub use_nats: bool,
    pub nats_url: String,
    pub nats_tls_required: bool,
    /// A local publication capability. Never sent to subscribers.
    pub auth_token: Option<String>,
    pub allowed_sources: Vec<String>,
    pub max_payload_bytes: usize,
    pub max_channel_length: usize,
    pub nats_mtls_ca_path: Option<String>,
    pub nats_mtls_client_cert_path: Option<String>,
    pub nats_mtls_client_key_path: Option<String>,
    /// File containing a random 32-byte group key, not a passphrase.
    pub wave_key_path: Option<String>,
    /// A receiver can omit the private signing key.
    pub signing_key_path: Option<String>,
    /// Publisher name to a file containing its raw Ed25519 public key.
    pub trusted_sources: HashMap<String, String>,
    pub persistence_enabled: bool,
    pub persistence_path: String,
    pub snapshot_interval: u64,
}

impl fmt::Debug for AetherConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AetherConfig")
            .field("use_nats", &self.use_nats)
            .field("enable_physics", &self.enable_physics)
            .field("persistence_enabled", &self.persistence_enabled)
            .finish_non_exhaustive()
    }
}

impl Default for AetherConfig {
    fn default() -> Self {
        Self {
            channel_buffer_size: 1000,
            max_pending_bytes: 16 * 1024 * 1024,
            max_propagation: 10,
            attenuation_factor: 0.95,
            min_amplitude: 0.01,
            enable_physics: true,
            decay_time_ms: 60_000,
            max_age_ms: 300_000,
            clock_skew_ms: 2_000,
            interference_window_ms: 20,
            capture_ratio: 2.0,
            capture_unread: true,
            replay_capacity: 65_536,
            use_nats: false,
            nats_url: "tls://localhost:4223".into(),
            nats_tls_required: true,
            auth_token: None,
            allowed_sources: Vec::new(),
            max_payload_bytes: 1024 * 1024,
            max_channel_length: 128,
            nats_mtls_ca_path: None,
            nats_mtls_client_cert_path: None,
            nats_mtls_client_key_path: None,
            wave_key_path: None,
            signing_key_path: None,
            trusted_sources: HashMap::new(),
            persistence_enabled: false,
            persistence_path: "./data/aether".into(),
            snapshot_interval: 1000,
        }
    }
}

fn invalid(reason: &str) -> AetherError {
    AetherError::ValidationFailed(reason.to_owned())
}

impl AetherConfig {
    pub fn validate(&self) -> Result<()> {
        if !(0.0..=1.0).contains(&self.attenuation_factor)
            || !(0.0..1.0).contains(&self.min_amplitude)
            || !self.capture_ratio.is_finite()
            || self.capture_ratio <= 1.0
            || self.decay_time_ms == 0
            || !(1..=i64::MAX as u64).contains(&self.max_age_ms)
            || self.clock_skew_ms > i64::MAX as u64
            || self.interference_window_ms > 60_000
            || self.window().as_millis() >= u128::from(self.max_age_ms)
            || !(1..=1_048_576).contains(&self.channel_buffer_size)
            || self.max_pending_bytes == 0
            || self.max_propagation == 0
            || self.replay_capacity == 0
            || self.max_channel_length == 0
            || self.max_payload_bytes == 0
            || self
                .auth_token
                .as_ref()
                .is_some_and(|t| t.trim().is_empty())
        {
            return Err(invalid("invalid wave policy or capacity"));
        }
        let present = |path: &Option<String>| path.as_ref().is_some_and(|s| !s.trim().is_empty());
        if self.use_nats
            && (!self.nats_tls_required
                || !self.nats_url.starts_with("tls://")
                || !present(&self.nats_mtls_ca_path)
                || !present(&self.nats_mtls_client_cert_path)
                || !present(&self.nats_mtls_client_key_path))
        {
            return Err(invalid(
                "NATS requires tls://, TLS enforcement, CA, client certificate and client key",
            ));
        }
        if self.use_nats && self.trusted_sources.is_empty() {
            return Err(invalid("NATS requires trusted publisher keys"));
        }
        if (self.use_nats || self.persistence_enabled) && !present(&self.wave_key_path) {
            return Err(invalid("NATS and persistence require a wave_key_path"));
        }
        Ok(())
    }

    pub(crate) fn window(&self) -> Duration {
        if self.enable_physics {
            Duration::from_millis(self.interference_window_ms)
        } else {
            Duration::ZERO
        }
    }

    // Bytes are JSON arrays on the wire. Bound the entire envelope before
    // decoding, including channel, source, metadata and authentication overhead.
    pub(crate) fn frame_limit(&self) -> usize {
        self.max_payload_bytes
            .saturating_mul(4)
            .saturating_add(self.max_channel_length)
            .saturating_add(16 * 1024)
    }

    /// Common admission boundary for the local publisher and the spatial
    /// transducer. Strip the local capability before either representation.
    pub(crate) fn prepare_emission(&self, wave: &mut Wave, now: DateTime<Utc>) -> Result<()> {
        if self
            .auth_token
            .as_deref()
            .is_some_and(|token| Some(token) != wave.auth_token())
        {
            return Err(AetherError::AuthorizationFailed(
                "missing or invalid local token".into(),
            ));
        }
        wave.clear_auth_token();
        self.validate_wave(wave, now)
    }

    pub(crate) fn validate_wave(&self, wave: &Wave, now: DateTime<Utc>) -> Result<()> {
        if !wave.is_compatible()
            || !wave.channel().valid(self.max_channel_length, false)
            || !(0.0..=1.0).contains(&wave.amplitude().value())
            || !wave.phase().is_finite()
            || wave
                .source()
                .is_some_and(|s| s.is_empty() || s.len() > 256 || s.contains(char::is_control))
            || wave
                .interference_key()
                .is_some_and(|s| s.is_empty() || s.len() > 256)
            || wave.metadata().get("auth_token").is_some()
            || wave.decay_origin() < *wave.timestamp()
            || (wave.decay_origin() - now).num_milliseconds() > self.clock_skew_ms as i64
        {
            return Err(invalid("invalid wave fields, schema or timestamp"));
        }
        if !self.allowed_sources.is_empty()
            && !self
                .allowed_sources
                .iter()
                .any(|s| Some(s.as_str()) == wave.source())
        {
            return Err(AetherError::AuthorizationFailed(
                "source not allowed".into(),
            ));
        }
        let size = |value: &serde_json::Value| {
            serde_json::to_vec(value)
                .map(|v| v.len())
                .map_err(|_| invalid("invalid JSON"))
        };
        let payload_len = match wave.payload_bytes() {
            Some(bytes) if wave.payload().is_null() => bytes.len(),
            Some(_) => return Err(invalid("ambiguous payload")),
            None => size(wave.payload())?,
        };
        if payload_len > self.max_payload_bytes || size(wave.metadata())? > 8192 {
            return Err(invalid("payload or metadata too large"));
        }
        Ok(())
    }

    /// A hard expiry and hop bound still apply with physics disabled.
    pub(crate) fn visible(&self, wave: &mut Wave, now: DateTime<Utc>) -> bool {
        if self.enable_physics {
            wave.decay_at(now, self.decay_time_ms);
        }
        self.within_limits(wave, now)
    }

    /// Hard limits shared with a material whose PDE provides the attenuation.
    pub(crate) fn within_limits(&self, wave: &Wave, now: DateTime<Utc>) -> bool {
        (now - *wave.timestamp()).num_milliseconds() < self.max_age_ms as i64
            && (1..=self.max_propagation).contains(&wave.propagation_count())
            && wave.is_valid_with_threshold(self.min_amplitude)
    }
}
