//! One bounded interference window for a transmitter or a receiver.
//! A wave owns its deadline. New arrivals never extend the deadline.

use crate::{
    envelope::Staged, physics::resultant, wave::decay_factor, AetherConfig, AetherError, Result,
    Wave,
};
use chrono::{DateTime, Utc};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, RwLock, Weak},
};
use tokio::time::Instant;

struct Pending {
    deadline: Instant,
    signal: Signal,
    record: Staged,
}

struct Signal {
    channel: String,
    key: Option<String>,
    emitted: DateTime<Utc>,
    measured: DateTime<Utc>,
    strength: f64,
    phase: f64,
}

impl Signal {
    fn new(wave: &Wave) -> Self {
        Self {
            channel: wave.channel().name().to_owned(),
            key: wave.interference_key().map(str::to_owned),
            emitted: *wave.timestamp(),
            measured: wave.decay_origin(),
            strength: wave.amplitude().value(),
            phase: wave.phase(),
        }
    }

    fn strength_at(&self, now: DateTime<Utc>, config: &AetherConfig) -> f64 {
        if (now - self.emitted).num_milliseconds() >= config.max_age_ms as i64 {
            return 0.0;
        }
        self.strength * decay_factor(self.measured, now, config.decay_time_ms)
    }

    fn overlaps(&self, wave: &Wave) -> bool {
        self.channel == wave.channel().name() && self.key.as_deref() == wave.interference_key()
    }
}

#[derive(Default)]
pub(crate) struct Field(VecDeque<Pending>);

impl Field {
    pub fn deadline(&self) -> Option<Instant> {
        self.0.front().map(|p| p.deadline)
    }

    pub fn release(&mut self) -> Result<Wave> {
        self.0
            .pop_front()
            .expect("only release a scheduled deadline")
            .record
            .release()
    }

    /// The caller drains elapsed deadlines first and samples both waves at 'now'.
    /// Returns the number of suppressed records, including the incoming one.
    pub fn admit(&mut self, wave: Wave, config: &AetherConfig, now: DateTime<Utc>) -> Result<u64> {
        let strength = wave.amplitude().value();
        let timestamp = *wave.timestamp();
        let mut cancel_pair = None;
        let mut displaced = Vec::new();
        let mut remaining_bytes = 0usize;
        for (idx, pending) in self.0.iter().enumerate() {
            remaining_bytes = remaining_bytes.saturating_add(pending.record.len());
            let other = &pending.signal;
            if !other.overlaps(&wave) {
                continue;
            }
            let other_strength = other.strength_at(now, config);
            if other_strength <= config.min_amplitude {
                continue;
            }
            // Reordering on the network must not allow an older weak frame
            // to reappear while its stronger successor is still in the field.
            if other.emitted >= timestamp && other_strength >= config.capture_ratio * strength {
                return Ok(1);
            }
            if timestamp >= other.emitted && strength >= config.capture_ratio * other_strength {
                displaced.push(idx);
                remaining_bytes -= pending.record.len();
            } else if cancel_pair.is_none()
                && resultant(strength, other_strength, wave.phase() - other.phase)
                    <= config.min_amplitude.max(f64::EPSILON)
            {
                cancel_pair = Some(idx);
            }
        }
        if let Some(idx) = cancel_pair {
            self.0.remove(idx);
            return Ok(2);
        }
        if self.0.len() >= config.channel_buffer_size && displaced.is_empty() {
            return Err(AetherError::CapacityExceeded);
        }

        // Seal successfully before destroying a previous candidate. Removing
        // a record drops its only staging key, with no persistent key wrap.
        let record = Staged::new(&wave)?;
        if remaining_bytes.saturating_add(record.len()) > config.max_pending_bytes {
            return Err(AetherError::CapacityExceeded);
        }
        let count = displaced.len() as u64;
        if count > 0 {
            let mut remove = displaced.into_iter().peekable();
            let mut index = 0;
            self.0.retain(|_| {
                let keep = remove.next_if_eq(&index).is_none();
                index += 1;
                keep
            });
        }
        self.0.push_back(Pending {
            deadline: Instant::now() + config.window(),
            signal: Signal::new(&wave),
            record,
        });
        Ok(count)
    }
}

/// All pattern queues reference one sealed copy. Readers that have already
/// opened a wave keep their own value. Revocation wins against later readers.
pub(crate) struct Queued {
    signal: Signal,
    record: RwLock<Option<Staged>>,
}

impl Queued {
    pub fn read(&self) -> Result<Option<Wave>> {
        self.record
            .read()
            .unwrap()
            .as_ref()
            .map(Staged::read)
            .transpose()
    }
}

#[derive(Default)]
pub(crate) struct Unread(Vec<Weak<Queued>>);

impl Unread {
    pub fn enqueue(
        &mut self,
        wave: &Wave,
        config: &AetherConfig,
        now: DateTime<Utc>,
    ) -> Result<(Arc<Queued>, u64)> {
        let queued = Arc::new(Queued {
            signal: Signal::new(wave),
            record: RwLock::new(Some(Staged::new(wave)?)),
        });
        let mut revoked = 0;
        if config.enable_physics && config.capture_unread {
            // Weak references cannot extend the lifetime of any queued key.
            self.0.retain(|reference| {
                let Some(previous) = reference.upgrade() else {
                    return false;
                };
                let old = &previous.signal;
                let strength = old.strength_at(now, config);
                if strength <= config.min_amplitude {
                    previous.record.write().unwrap().take();
                    return false;
                }
                if old.overlaps(wave)
                    && old.emitted <= *wave.timestamp()
                    && wave.amplitude().value() >= config.capture_ratio * strength
                {
                    previous.record.write().unwrap().take();
                    revoked += 1;
                    return false;
                }
                true
            });
            self.0.push(Arc::downgrade(&queued));
        }
        Ok((queued, revoked))
    }
}

/// Reconstruct an unread view from the journal. Compare at one observation
/// time, newest first, then return survivors in the original append order.
pub(crate) fn filter_recovery(waves: &mut Vec<Wave>, ratio: f64) {
    let mut indices = (0..waves.len()).collect::<Vec<_>>();
    indices.sort_unstable_by(|&i, &j| {
        waves[j]
            .timestamp()
            .cmp(waves[i].timestamp())
            .then_with(|| {
                waves[j]
                    .amplitude()
                    .value()
                    .total_cmp(&waves[i].amplitude().value())
            })
    });
    let mut peaks = HashMap::new();
    let mut keep = vec![true; waves.len()];
    for i in indices {
        let wave = &waves[i];
        let strength = wave.amplitude().value();
        let peak = peaks
            .entry((wave.channel(), wave.interference_key()))
            .or_insert(0.0_f64);
        keep[i] = *peak < ratio * strength;
        *peak = peak.max(strength);
    }
    let mut decisions = keep.into_iter();
    waves.retain(|_| decisions.next().unwrap());
}
