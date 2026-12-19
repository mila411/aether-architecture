//! A shared physical medium. Only a released wave reaches disk, NATS or a listener.

pub use crate::policy::AetherConfig;
use crate::{
    envelope::{GroupKey, Wire, SUBJECT},
    field::{Field, Queued, Unread},
    AetherError, AetherSnapshot, Channel, Result, Wave, WaveStore,
};
use async_nats::{Client, ConnectOptions};
use chrono::Utc;
use futures::StreamExt;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    path::Path,
    sync::{Arc, Mutex},
};
use tokio::{
    sync::{broadcast, mpsc, oneshot, OnceCell, RwLock},
    task::JoinHandle,
    time::sleep_until,
};
use uuid::Uuid;

#[derive(Debug, Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AetherStats {
    /// Outgoing waves released after the window.
    pub total_waves: u64,
    pub active_channels: usize,
    pub total_vibrators: usize,
    pub suppressed_waves: u64,
    pub revoked_waves: u64,
    pub expired_waves: u64,
    pub rejected_frames: u64,
    pub replayed_frames: u64,
    pub received_waves: u64,
    pub delivery_errors: u64,
}

#[derive(Clone)]
pub struct Aether {
    medium: Arc<Medium>,
    publisher: Arc<OnceCell<mpsc::Sender<Command>>>,
    listener: Arc<OnceCell<Listener>>,
}

struct Listener(JoinHandle<()>);

impl Drop for Listener {
    fn drop(&mut self) {
        self.0.abort();
    }
}

struct Medium {
    config: Arc<AetherConfig>,
    channels: RwLock<HashMap<Channel, broadcast::Sender<Arc<Queued>>>>,
    stats: Mutex<AetherStats>,
    unread: Mutex<Unread>,
    client: OnceCell<Client>,
    wire: Option<Wire>,
    store: Option<WaveStore>,
}

/// A subscriber rechecks lifetime and amplitude at the moment of observation.
pub struct Subscription {
    rx: broadcast::Receiver<Arc<Queued>>,
    config: Arc<AetherConfig>,
}

impl Subscription {
    fn observe(&self, wave: Arc<Queued>) -> Option<Wave> {
        let mut wave = wave.read().unwrap_or_else(|_| {
            metrics::counter!("aether_queue_errors_total").increment(1);
            None
        })?;
        self.config.visible(&mut wave, Utc::now()).then_some(wave)
    }

    pub async fn recv(&mut self) -> std::result::Result<Wave, broadcast::error::RecvError> {
        loop {
            let wave = self.rx.recv().await?;
            if let Some(wave) = self.observe(wave) {
                return Ok(wave);
            }
        }
    }

    pub fn try_recv(&mut self) -> std::result::Result<Wave, broadcast::error::TryRecvError> {
        loop {
            let wave = self.rx.try_recv()?;
            if let Some(wave) = self.observe(wave) {
                return Ok(wave);
            }
        }
    }
}

impl Default for Aether {
    fn default() -> Self {
        Self::new(AetherConfig::default())
    }
}

impl Aether {
    /// Convenience constructor for known-good local configuration.
    /// Use try_new for configuration supplied by a file or user.
    pub fn new(config: AetherConfig) -> Self {
        Self::try_new(config).expect("invalid Aether configuration")
    }

    pub fn try_new(config: AetherConfig) -> Result<Self> {
        config.validate()?;
        let key = config
            .wave_key_path
            .as_deref()
            .map(|path| GroupKey::load(Path::new(path)).map(Arc::new))
            .transpose()?;
        let wire = if config.use_nats {
            Some(Wire::new(
                &config,
                key.clone().ok_or(AetherError::ProtectionFailed)?,
            )?)
        } else {
            None
        };
        let store = if config.persistence_enabled {
            Some(WaveStore::with_key(
                Path::new(&config.persistence_path),
                key.clone().ok_or(AetherError::ProtectionFailed)?,
            )?)
        } else {
            None
        };
        Ok(Self {
            medium: Arc::new(Medium {
                config: Arc::new(config),
                channels: RwLock::new(HashMap::new()),
                stats: Mutex::new(AetherStats::default()),
                unread: Mutex::default(),
                client: OnceCell::new(),
                wire,
                store,
            }),
            publisher: Arc::default(),
            listener: Arc::default(),
        })
    }

    /// Admit a wave. A later arrival can still suppress it until its deadline.
    /// Call flush to await publication and surface deferred I/O errors.
    pub async fn emit(&self, mut wave: Wave) -> Result<()> {
        let config = self.config();
        config.prepare_emission(&mut wave, Utc::now())?;
        if let Some(wire) = &self.medium.wire {
            wire.authorize(&wave)?;
        }
        if wave.propagation_count() >= config.max_propagation {
            self.medium.expired();
            return Ok(());
        }
        if config.enable_physics {
            wave.propagate_with(config.attenuation_factor);
        } else {
            wave.advance_hop();
        }
        if !config.visible(&mut wave, Utc::now()) {
            self.medium.expired();
            return Ok(());
        }
        if config.use_nats {
            self.medium.client().await?;
        }
        let tx = self
            .publisher
            .get_or_init(|| async {
                // Serialize admission, release, and flush barriers. Backpressure
                // callers instead of spawning one task per wave.
                let (tx, rx) = mpsc::channel(1);
                tokio::spawn(Arc::clone(&self.medium).publish_loop(rx));
                tx
            })
            .await;
        request(tx, |ack| Command::Offer(Box::new(wave), ack)).await
    }

    /// Finish all prior outgoing windows, flush NATS and sync the journal.
    /// This never forces a pending wave out before its original deadline.
    pub async fn flush(&self) -> Result<()> {
        if let Some(tx) = self.publisher.get() {
            request(tx, Command::Flush).await?;
        }
        Ok(())
    }

    /// Subscribe to a validated pattern. Wait for NATS subscription readiness
    /// before acknowledging, including the first subscription on a connection.
    pub async fn try_subscribe(&self, channel: &Channel) -> Result<Subscription> {
        if !channel.valid(self.config().max_channel_length, true) {
            return Err(AetherError::ValidationFailed("invalid subscription".into()));
        }
        let rx = {
            let mut channels = self.medium.channels.write().await;
            channels.retain(|_, sender| sender.receiver_count() > 0);
            let rx = channels
                .entry(channel.clone())
                .or_insert_with(|| broadcast::channel(self.config().channel_buffer_size).0)
                .subscribe();
            metrics::gauge!("aether_active_channels").set(channels.len() as f64);
            rx
        };
        if self.config().use_nats {
            let listener = self
                .listener
                .get_or_try_init(|| async {
                    let client = self.medium.client().await?;
                    let sub = client.subscribe(SUBJECT).await.map_err(transport)?;
                    client.flush().await.map_err(transport)?;
                    Ok::<_, AetherError>(Listener(tokio::spawn(
                        Arc::clone(&self.medium).listen(sub),
                    )))
                })
                .await?;
            if listener.0.is_finished() {
                return Err(AetherError::ConnectionFailed(
                    "NATS subscription ended".into(),
                ));
            }
        }
        Ok(Subscription {
            rx,
            config: Arc::clone(&self.medium.config),
        })
    }

    /// Convenience for known-good local subscriptions.
    pub async fn subscribe(&self, channel: &Channel) -> Subscription {
        self.try_subscribe(channel)
            .await
            .expect("Aether subscription failed")
    }

    pub async fn subscribe_many(&self, channels: Vec<Channel>) -> Vec<Subscription> {
        let mut receivers = Vec::new();
        for channel in channels {
            receivers.push(self.subscribe(&channel).await);
        }
        receivers
    }

    pub async fn stats(&self) -> AetherStats {
        let active_channels = self.active_channels().await.len();
        AetherStats {
            active_channels,
            ..*self.medium.stats.lock().unwrap()
        }
    }

    pub async fn active_channels(&self) -> Vec<String> {
        self.medium
            .channels
            .read()
            .await
            .iter()
            .filter(|(_, sender)| sender.receiver_count() > 0)
            .map(|(ch, _)| ch.name().to_owned())
            .collect()
    }

    pub async fn remove_channel(&self, channel: &Channel) -> Result<()> {
        self.medium
            .channels
            .write()
            .await
            .remove(channel)
            .map(|_| ())
            .ok_or_else(|| AetherError::ChannelNotFound(channel.name().into()))
    }

    pub async fn clear(&self) {
        self.medium.channels.write().await.clear();
    }

    pub fn config(&self) -> &AetherConfig {
        &self.medium.config
    }

    pub(crate) fn vibrator_count(&self, added: bool) {
        let mut stats = self.medium.stats.lock().unwrap();
        if added {
            stats.total_vibrators += 1;
        } else {
            stats.total_vibrators -= 1;
        }
    }

    /// Return still-visible outgoing records after the last checkpoint.
    pub fn recover_waves(&self) -> Result<Vec<Wave>> {
        let Some(store) = &self.medium.store else {
            return Ok(Vec::new());
        };
        let start = store
            .load_snapshot()?
            .map(|s| s.last_index.saturating_add(1))
            .unwrap_or(0);
        let mut waves = store.read_from(start)?;
        let now = Utc::now();
        for wave in &waves {
            self.config().validate_wave(wave, now)?;
        }
        waves.retain_mut(|wave| self.config().visible(wave, now));
        if self.config().enable_physics && self.config().capture_unread {
            crate::field::filter_recovery(&mut waves, self.config().capture_ratio);
        }
        Ok(waves)
    }
}

type Ack = oneshot::Sender<Result<()>>;

enum Command {
    Offer(Box<Wave>, Ack),
    Flush(Ack),
}

fn transport(err: impl std::fmt::Display) -> AetherError {
    AetherError::TransmissionFailed(err.to_string())
}

async fn request(tx: &mpsc::Sender<Command>, command: impl FnOnce(Ack) -> Command) -> Result<()> {
    let (ack, reply) = oneshot::channel();
    tx.send(command(ack))
        .await
        .map_err(|_| transport("publisher closed"))?;
    reply.await.map_err(transport)?
}

async fn next_deadline(field: &Field) {
    match field.deadline() {
        Some(deadline) => sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

impl Medium {
    fn expired(&self) {
        self.stats.lock().unwrap().expired_waves += 1;
        metrics::counter!("aether_expired_total").increment(1);
    }

    fn admit(&self, field: &mut Field, mut wave: Wave) -> Result<()> {
        let now = Utc::now();
        if !self.config.visible(&mut wave, now) {
            self.expired();
            return Ok(());
        }
        let removed = field.admit(wave, &self.config, now)?;
        self.stats.lock().unwrap().suppressed_waves += removed;
        metrics::counter!("aether_suppressed_total").increment(removed);
        Ok(())
    }

    async fn publish_loop(self: Arc<Self>, mut commands: mpsc::Receiver<Command>) {
        let mut field = Field::default();
        let mut failure = None;
        loop {
            tokio::select! {
                biased;
                _ = next_deadline(&field) => self.release(&mut field, &mut failure).await,
                command = commands.recv() => match command {
                    Some(Command::Offer(wave, ack)) => {
                        let result = if self.config.window().is_zero() {
                            self.publish(*wave).await
                        } else {
                            self.admit(&mut field, *wave)
                        };
                        let _ = ack.send(result);
                    }
                    barrier => {
                        while let Some(deadline) = field.deadline() {
                            sleep_until(deadline).await;
                            self.release(&mut field, &mut failure).await;
                        }
                        let synced = self.sync().await;
                        if let Some(Command::Flush(ack)) = barrier {
                            let _ = ack.send(failure.take().map_or(synced, Err));
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }

    async fn release(&self, field: &mut Field, failure: &mut Option<AetherError>) {
        let result = match field.release() {
            Ok(wave) => self.publish(wave).await,
            Err(e) => Err(e),
        };
        if let Err(err) = result {
            self.stats.lock().unwrap().delivery_errors += 1;
            tracing::error!("deferred publication failed: {}", err);
            failure.get_or_insert(err);
        }
    }

    async fn sync(&self) -> Result<()> {
        if let Some(client) = self.client.get() {
            client.flush().await.map_err(transport)?;
        }
        if let Some(store) = &self.store {
            let store = store.clone();
            tokio::task::spawn_blocking(move || store.flush())
                .await
                .map_err(transport)??;
        }
        Ok(())
    }

    async fn publish(&self, mut wave: Wave) -> Result<()> {
        if !self.config.visible(&mut wave, Utc::now()) {
            self.expired();
            return Ok(());
        }
        if let Some(wire) = &self.wire {
            let packet = wire.encode(&wave)?;
            self.client()
                .await?
                .publish(SUBJECT, packet.into())
                .await
                .map_err(transport)?;
        } else {
            self.distribute(&wave).await?;
        }
        let stats = {
            let mut stats = self.stats.lock().unwrap();
            stats.total_waves += 1;
            *stats
        };
        metrics::counter!("aether_waves_total").increment(1);
        if let Some(store) = &self.store {
            let store = store.clone();
            let interval = self.config.snapshot_interval;
            tokio::task::spawn_blocking(move || -> Result<()> {
                let index = store.append_wave(&wave)?;
                if interval > 0 && stats.total_waves.is_multiple_of(interval) {
                    store.save_snapshot(&AetherSnapshot {
                        last_index: index,
                        stats,
                        timestamp: Utc::now(),
                    })?;
                }
                Ok(())
            })
            .await
            .map_err(transport)??;
        }
        Ok(())
    }

    async fn distribute(&self, wave: &Wave) -> Result<()> {
        let channels = self.channels.read().await;
        let mut matching = channels
            .iter()
            .filter(|(pattern, sender)| {
                sender.receiver_count() > 0 && wave.channel().matches(pattern)
            })
            .peekable();
        if matching.peek().is_none() {
            return Ok(());
        }
        let (queued, revoked) =
            self.unread
                .lock()
                .unwrap()
                .enqueue(wave, &self.config, Utc::now())?;
        self.stats.lock().unwrap().revoked_waves += revoked;
        metrics::counter!("aether_revoked_total").increment(revoked);
        for (_, sender) in matching {
            let _ = sender.send(Arc::clone(&queued));
        }
        Ok(())
    }

    async fn client(&self) -> Result<&Client> {
        let config = &self.config;
        self.client
            .get_or_try_init(|| async {
                let path = |p: &Option<String>| {
                    p.as_deref()
                        .map(std::path::PathBuf::from)
                        .ok_or_else(|| AetherError::ValidationFailed("missing TLS file".into()))
                };
                ConnectOptions::new()
                    .require_tls(true)
                    .add_root_certificates(path(&config.nats_mtls_ca_path)?)
                    .add_client_certificate(
                        path(&config.nats_mtls_client_cert_path)?,
                        path(&config.nats_mtls_client_key_path)?,
                    )
                    .connect(config.nats_url.as_str())
                    .await
                    .map_err(|err| AetherError::ConnectionFailed(err.to_string()))
            })
            .await
    }

    // One authenticated stream per medium, even with overlapping patterns.
    async fn listen(self: Arc<Self>, mut sub: async_nats::Subscriber) {
        let mut field = Field::default();
        let mut seen = ReplayWindow::default();
        loop {
            tokio::select! {
                biased;
                _ = next_deadline(&field) => match field.release() {
                    Ok(mut wave) => {
                        if !self.config.visible(&mut wave, Utc::now()) {
                            self.expired();
                        } else if self.distribute(&wave).await.is_err() {
                            self.rejected();
                        }
                    }
                    Err(_) => self.rejected(),
                },
                packet = sub.next() => {
                    let Some(packet) = packet else { break };
                    if packet.subject.as_str() != SUBJECT
                        || self.ingest(&packet.payload, &mut seen, &mut field).await.is_err() {
                        self.rejected();
                    }
                }
            }
        }
        self.channels.write().await.clear();
    }

    fn rejected(&self) {
        self.stats.lock().unwrap().rejected_frames += 1;
        metrics::counter!("aether_rejected_frames_total").increment(1);
    }

    async fn ingest(
        &self,
        packet: &[u8],
        seen: &mut ReplayWindow,
        field: &mut Field,
    ) -> Result<()> {
        if packet.len() > self.config.frame_limit() {
            return Err(AetherError::ValidationFailed("frame too large".into()));
        }
        let mut wave: Wave = self
            .wire
            .as_ref()
            .ok_or(AetherError::ProtectionFailed)?
            .decode(packet)?;
        let now = Utc::now();
        self.config.validate_wave(&wave, now)?;
        if !self.config.visible(&mut wave, now) {
            self.expired();
            return Ok(());
        }
        if !self
            .channels
            .read()
            .await
            .iter()
            .any(|(ch, tx)| tx.receiver_count() > 0 && wave.channel().matches(ch))
        {
            return Ok(());
        }
        if !seen.accept(&wave, &self.config, now.timestamp_millis())? {
            self.stats.lock().unwrap().replayed_frames += 1;
            return Ok(());
        }
        self.stats.lock().unwrap().received_waves += 1;
        if self.config.window().is_zero() {
            self.distribute(&wave).await?;
        } else {
            self.admit(field, wave)?;
        }
        Ok(())
    }
}

type FrameId = (Uuid, u32);

/// Never evict an unexpired ID to make room for a new frame.
#[derive(Default)]
struct ReplayWindow {
    ids: HashSet<FrameId>,
    expiry: BinaryHeap<Reverse<(i64, FrameId)>>,
}

impl ReplayWindow {
    fn accept(&mut self, wave: &Wave, config: &AetherConfig, now_ms: i64) -> Result<bool> {
        while let Some(&Reverse((until, id))) = self.expiry.peek() {
            if until >= now_ms {
                break;
            }
            self.expiry.pop();
            self.ids.remove(&id);
        }
        let id = (*wave.id(), wave.propagation_count());
        if self.ids.contains(&id) {
            return Ok(false);
        }
        if self.ids.len() >= config.replay_capacity {
            return Err(AetherError::CapacityExceeded);
        }
        let expiry = wave
            .timestamp()
            .timestamp_millis()
            .saturating_add(config.max_age_ms as i64);
        self.ids.insert(id);
        self.expiry.push(Reverse((expiry, id)));
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::wave::WaveType;

    #[test]
    fn replay_capacity_fails_closed_until_the_id_expires() {
        let config = AetherConfig {
            replay_capacity: 1,
            ..Default::default()
        };
        let mut cache = ReplayWindow::default();
        let wave = Wave::builder("sample").build();
        let now = wave.timestamp().timestamp_millis();
        assert!(cache.accept(&wave, &config, now).unwrap());
        assert!(!cache.accept(&wave, &config, now).unwrap());
        let later = now + config.max_age_ms as i64 + 1;
        let new = Wave::builder("sample")
            .timestamp(chrono::DateTime::from_timestamp_millis(later).unwrap())
            .build();
        assert!(matches!(
            cache.accept(&new, &config, now),
            Err(AetherError::CapacityExceeded)
        ));
        assert!(!cache.accept(&wave, &config, now).unwrap());
        assert!(cache.accept(&new, &config, later).unwrap());
    }

    #[tokio::test]
    async fn test_aether_creation() {
        let aether = Aether::new(AetherConfig {
            use_nats: false,
            ..AetherConfig::default()
        });
        let stats = aether.stats().await;
        assert_eq!(stats.active_channels, 0);
    }

    #[tokio::test]
    async fn test_emit_and_subscribe() {
        let aether = Aether::new(AetherConfig {
            use_nats: false,
            ..AetherConfig::default()
        });
        let channel = Channel::new("test.channel");

        let mut receiver = aether.subscribe(&channel).await;

        let wave = Wave::builder(channel.clone())
            .payload(serde_json::json!({"message": "hello"}))
            .build();

        aether.emit(wave.clone()).await.unwrap();

        let received = receiver.recv().await.unwrap();
        assert_eq!(received.channel().name(), channel.name());
    }

    #[tokio::test]
    async fn test_multiple_subscribers() {
        let aether = Aether::new(AetherConfig {
            use_nats: false,
            ..AetherConfig::default()
        });
        let channel = Channel::new("broadcast");

        let mut rx1 = aether.subscribe(&channel).await;
        let mut rx2 = aether.subscribe(&channel).await;

        let wave = Wave::builder(channel.clone())
            .wave_type(WaveType::Broadcast)
            .payload(serde_json::json!({"data": "test"}))
            .build();

        aether.emit(wave).await.unwrap();

        assert!(rx1.recv().await.is_ok());
        assert!(rx2.recv().await.is_ok());
    }
}
