use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde::de::DeserializeOwned;
use tisty_plugin::compiled;
use tisty_plugin::directory::{Floor, Held};
use tisty_plugin::keys::{self, KEPT_LIST as LIST, Keys, Roots};
use tisty_plugin::sealed::Sealed;
use tisty_plugin::trust::Trust;

const FLOOR: &str = "addon-directory-floor.json";

static TAKING: Mutex<()> = Mutex::new(());

pub struct Keyring {
    roots: Option<Roots>,
    keys: Option<Keys>,
    list: Option<Sealed>,
    floor: Option<Floor>,
    clock: u64,
}

fn now() -> u64 {
    u64::try_from(jiff::Timestamp::now().as_second()).unwrap_or(0)
}

fn read<T: DeserializeOwned>(at: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(at).ok()?).ok()
}

fn write(home: &Path, name: &str, said: &impl Serialize) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let written = home.join(format!(".{name}.incoming"));
    std::fs::write(
        &written,
        serde_json::to_vec(said).map_err(std::io::Error::other)?,
    )?;
    std::fs::rename(written, home.join(name))
}

impl Keyring {
    pub fn at(home: &Path) -> Self {
        Self::with(home, compiled::roots(), compiled::list(), now())
    }

    pub fn with(home: &Path, roots: Option<&Roots>, built: Option<&Sealed>, clock: u64) -> Self {
        let (keys, list) = roots
            .and_then(|roots| keys::in_force(home, roots, built))
            .unzip();
        Self {
            roots: roots.cloned(),
            keys,
            list,
            floor: read(&home.join(FLOOR)),
            clock,
        }
    }

    pub const fn has_roots(&self) -> bool {
        self.roots.is_some()
    }

    pub const fn held(&self) -> Held<'_> {
        Held {
            roots: self.roots.as_ref(),
            keys: self.keys.as_ref(),
            floor: self.floor.as_ref(),
            clock: self.clock,
        }
    }

    pub fn trust(&self) -> Trust<'_> {
        self.held().trust(self.keys.as_ref())
    }

    pub const fn list(&self) -> Option<&Sealed> {
        self.list.as_ref()
    }

    pub fn take(&mut self, home: &Path, keys: Keys, list: &Sealed) -> std::io::Result<()> {
        let _alone = TAKING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let since = Self::with(home, self.roots.as_ref(), self.list.as_ref(), self.clock);
        if since
            .keys
            .as_ref()
            .is_some_and(|one| one.serial >= keys.serial)
        {
            (self.keys, self.list) = (since.keys, since.list);
            return Ok(());
        }
        write(home, LIST, list)?;
        (self.keys, self.list) = (Some(keys), Some(list.clone()));
        Ok(())
    }

    pub fn reach(&mut self, home: &Path, floor: Floor) -> std::io::Result<()> {
        write(home, FLOOR, &floor)?;
        self.floor = Some(floor);
        Ok(())
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Carried {
    #[serde(default)]
    plugin_keys: Option<Sealed>,
}

pub fn from_feed(home: &Path, said: &str) -> bool {
    taken_from(home, said, &mut Keyring::at(home))
}

fn taken_from(home: &Path, said: &str, keyring: &mut Keyring) -> bool {
    let Ok(Carried {
        plugin_keys: Some(list),
    }) = serde_json::from_str(said)
    else {
        return false;
    };
    let newer = keyring.roots.as_ref().and_then(|roots| {
        keys::newer(keyring.keys.as_ref(), &list, roots)
            .ok()
            .flatten()
    });
    newer.is_some_and(|keys| keyring.take(home, keys, &list).is_ok())
}

#[cfg(test)]
#[path = "plugin_keys_test.rs"]
mod tests;
