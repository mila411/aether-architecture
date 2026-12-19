//! Encrypted outgoing journal. Record indices and snapshot metadata are
//! authenticated. A snapshot is a checkpoint, not a copy of the log.

use crate::{envelope::GroupKey, AetherError, AetherStats, Result, Wave};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sled::{Db, Tree};
use std::{path::Path, sync::Arc};

const KEY_SNAPSHOT: &[u8] = b"aether/snapshot/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AetherSnapshot {
    pub last_index: u64,
    pub stats: AetherStats,
    pub timestamp: DateTime<Utc>,
}

#[derive(Clone)]
pub struct WaveStore {
    db: Db,
    log: Tree,
    key: Arc<GroupKey>,
}

fn storage(err: sled::Error) -> AetherError {
    AetherError::PersistenceError(err.to_string())
}

fn domain(index: &[u8]) -> Vec<u8> {
    [b"aether/log/v1/".as_slice(), index].concat()
}

impl WaveStore {
    pub fn open(path: impl AsRef<Path>, key_path: impl AsRef<Path>) -> Result<Self> {
        Self::with_key(path.as_ref(), Arc::new(GroupKey::load(key_path.as_ref())?))
    }

    pub(crate) fn with_key(path: &Path, key: Arc<GroupKey>) -> Result<Self> {
        let db = sled::open(path).map_err(storage)?;
        let log = db.open_tree("log").map_err(storage)?;
        let store = Self { db, log, key };
        // Fail before appending to an old plaintext or differently keyed log.
        if let Some((index, value)) = store.log.last().map_err(storage)? {
            store.key.decode::<Wave>(&domain(&index), &value)?;
        }
        store.load_snapshot()?;
        Ok(store)
    }

    pub fn append_wave(&self, wave: &Wave) -> Result<u64> {
        let index = self.db.generate_id().map_err(storage)?;
        let key = index.to_be_bytes();
        let value = self.key.encode(&domain(&key), wave)?;
        self.log.insert(key, value).map_err(storage)?;
        Ok(index)
    }

    pub fn load_snapshot(&self) -> Result<Option<AetherSnapshot>> {
        self.db
            .get(KEY_SNAPSHOT)
            .map_err(storage)?
            .map(|value| self.key.decode(KEY_SNAPSHOT, &value))
            .transpose()
    }

    pub fn save_snapshot(&self, snapshot: &AetherSnapshot) -> Result<()> {
        self.db
            .insert(KEY_SNAPSHOT, self.key.encode(KEY_SNAPSHOT, snapshot)?)
            .map_err(storage)?;
        Ok(())
    }

    pub fn read_from(&self, start_index: u64) -> Result<Vec<Wave>> {
        self.log
            .range(start_index.to_be_bytes()..)
            .map(|entry| {
                let (index, value) = entry.map_err(storage)?;
                self.key.decode(&domain(&index), &value)
            })
            .collect()
    }

    pub fn flush(&self) -> Result<()> {
        self.db.flush().map_err(storage)?;
        Ok(())
    }
}
