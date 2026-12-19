//! A single writer holds the staging name until a complete checkpoint
//! can replace the old one. Analysis failures never overwrite the input.
use super::Result;
use aether_optics::ether::World;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const LIMIT: u64 = 2 * 1024 * 1024;

pub fn load(path: &Path) -> Result<World> {
    if !path.symlink_metadata()?.is_file() {
        return Err("expected an ordinary medium file".into());
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT as usize {
        return Err("image exceeds the instrument limit".into());
    }
    Ok(World::thaw(&bytes)?)
}

struct Pending {
    path: PathBuf,
    owned: bool,
}

impl Drop for Pending {
    fn drop(&mut self) {
        if self.owned {
            let _ = fs::remove_file(&self.path);
        }
    }
}

pub fn update(
    path: &Path,
    create: bool,
    run: impl FnOnce() -> Result<(World, String)>,
) -> Result<String> {
    let mut name = path.as_os_str().to_owned();
    name.push(".pending");
    let mut file = File::create_new(&name)?;
    let mut guard = Pending {
        path: name.into(),
        owned: true,
    };
    let (instrument, response) = run()?;
    let bytes = instrument.freeze();
    if bytes.len() > LIMIT as usize {
        return Err("image exceeds the instrument limit".into());
    }
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    if create {
        // Atomic no-clobber publication, even if the target appeared mid-run.
        fs::hard_link(&guard.path, path)?;
    } else {
        fs::rename(&guard.path, path)?;
        // Once renamed, another writer can already own the staging name.
        guard.owned = false;
    }
    Ok(response)
}
