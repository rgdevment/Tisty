//! What a person saves for a plugin to be sent to one host: sealed where the tokens of the cloud are, and never told.
//! Beside it, only a file that says which secrets there are and for which host.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use tisty_carrier::Hitch;
use tisty_core::witness::{self, Fact, channel};
use tisty_plugin::settings::{Kind, Setting};
use zeroize::{Zeroize, Zeroizing};

use crate::reaching::{plugin_secrets, plugin_secrets_noted};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

// Named by chance, so two folders of Tisty on one computer never share what the system keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Index {
    entry: ulid::Ulid,
    saved: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct One {
    host: String,
    value: String,
}

impl Drop for One {
    fn drop(&mut self) {
        self.value.zeroize();
    }
}

type Sealed = BTreeMap<String, One>;

fn at(private: &Path, id: &str) -> PathBuf {
    plugin_secrets_noted(private).join(format!("{id}.json"))
}

// One that is there and cannot be read is not the same as none: what it names would be left with no one to find it.
// One that says nothing names nothing, and must not keep its plugin from being removed.
fn index(private: &Path, id: &str) -> std::io::Result<Option<Index>> {
    match std::fs::read(at(private, id)) {
        Ok(said) => Ok(serde_json::from_slice(&said).ok()),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(why),
    }
}

fn noted(private: &Path, id: &str, index: &Index) -> Result<(), Hitch> {
    let at = at(private, id);
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let said = serde_json::to_vec(index).map_err(|e| Hitch::Broke(e.to_string()))?;
    tisty_core::store::write_atomic(&at, &said).map_err(|e| Hitch::Broke(e.to_string()))
}

fn unnoted(at: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(at) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

fn key(id: &str, index: &Index) -> String {
    format!("{id}-{}", index.entry)
}

// What the system can no longer open is gone for good, so it counts as nothing kept.
fn opened(id: &str, index: &Index) -> Result<Sealed, Hitch> {
    let said = match plugin_secrets()?.read(&key(id, index)) {
        Ok(Some(said)) => Zeroizing::new(said),
        Ok(None) | Err(Hitch::Lost) => return Ok(Sealed::new()),
        Err(hitch) => return Err(hitch),
    };
    Ok(serde_json::from_str(&said).unwrap_or_default())
}

fn sealed(id: &str, index: &Index, all: &Sealed) -> Result<(), Hitch> {
    let said = serde_json::to_string(all).map_err(|_| Hitch::Broke("unwritable".into()))?;
    plugin_secrets()?.write(&key(id, index), &Zeroizing::new(said))
}

/// Which secrets the person saved, each with the host it is for. The system's keychain is not asked.
pub fn saved(private: &Path, id: &str) -> BTreeMap<String, String> {
    index(private, id)
        .ok()
        .flatten()
        .map(|one| one.saved)
        .unwrap_or_default()
}

pub fn keep(private: &Path, id: &str, setting: &str, host: &str, value: &str) -> Result<(), Hitch> {
    let _alone = alone();
    let (mut index, mut all) = match index(private, id)? {
        Some(index) => {
            let all = opened(id, &index)?;
            (index, all)
        }
        None => {
            let index = Index {
                entry: ulid::Ulid::generate(),
                saved: BTreeMap::new(),
            };
            // Named before anything is sealed, so nothing is ever kept that no one could find to let go.
            noted(private, id, &index)?;
            (index, Sealed::new())
        }
    };
    let one = One {
        host: host.to_owned(),
        value: value.to_owned(),
    };
    all.insert(setting.to_owned(), one);
    sealed(id, &index, &all)?;
    index.saved.insert(setting.to_owned(), host.to_owned());
    noted(private, id, &index)
}

/// The one saved for that setting and that host. One saved for another host is let go: it was given for that one alone.
pub fn told_to(
    private: &Path,
    id: &str,
    setting: &str,
    host: &str,
) -> Result<Option<Zeroizing<String>>, Hitch> {
    let _alone = alone();
    let Some(index) = index(private, id)? else {
        return Ok(None);
    };
    if !index.saved.contains_key(setting) {
        return Ok(None);
    }
    let all = opened(id, &index)?;
    let found = all
        .get(setting)
        .filter(|one| one.host == host)
        .map(|one| Zeroizing::new(one.value.clone()));
    if found.is_none() {
        only(private, id, index, all, &|kept, _| kept != setting)?;
    }
    Ok(found)
}

fn only(
    private: &Path,
    id: &str,
    mut index: Index,
    mut all: Sealed,
    stays: &dyn Fn(&str, &str) -> bool,
) -> Result<(), Hitch> {
    all.retain(|setting, one| stays(setting, &one.host));
    index.saved.retain(|setting, host| stays(setting, host));
    if index.saved.is_empty() {
        plugin_secrets()?.forget(&key(id, &index))?;
        return Ok(unnoted(&at(private, id))?);
    }
    sealed(id, &index, &all)?;
    noted(private, id, &index)
}

pub fn let_go(private: &Path, id: &str, setting: &str) -> Result<(), Hitch> {
    let _alone = alone();
    match index(private, id)? {
        Some(index) if index.saved.contains_key(setting) => {
            let all = opened(id, &index)?;
            only(private, id, index, all, &|kept, _| kept != setting)
        }
        _ => Ok(()),
    }
}

/// Lets go of what a newer version of the plugin no longer asks for, or asks for another host.
pub fn keep_declared(private: &Path, id: &str, settings: &[Setting]) -> Result<(), Hitch> {
    let _alone = alone();
    let declared = |setting: &str, host: &str| {
        settings.iter().any(|one| {
            one.id == setting && matches!(&one.kind, Kind::Secret { host: said } if said == host)
        })
    };
    match index(private, id)? {
        Some(index) if !index.saved.iter().all(|(one, host)| declared(one, host)) => {
            let all = opened(id, &index)?;
            only(private, id, index, all, &declared)
        }
        _ => Ok(()),
    }
}

/// Every secret of one plugin. One that never kept any asks the system nothing.
pub fn forget(private: &Path, id: &str) -> std::io::Result<()> {
    let _alone = alone();
    if let Some(index) = index(private, id)? {
        plugin_secrets()
            .and_then(|kept| kept.forget(&key(id, &index)))
            .map_err(|hitch| std::io::Error::other(hitch.code()))?;
    }
    unnoted(&at(private, id))
}

/// Every secret of every plugin: the system would keep them after Tisty is gone.
pub fn forget_all(private: &Path) {
    forget_those(private, &|_| true);
}

/// Those of plugins no longer installed: another copy of Tisty on this computer may have removed one it could not see.
/// A list with none in it, or one that cannot be read, says nothing of what was removed, so nothing goes.
pub fn forget_removed(private: &Path, plugins: &Path) {
    let records = plugins.join(tisty_plugin::record::RECORDS);
    let told = std::fs::read_dir(&records).is_ok_and(|all| {
        all.flatten()
            .any(|one| one.path().extension().is_some_and(|ends| ends == "json"))
    });
    if !told {
        return;
    }
    forget_those(private, &|id| {
        matches!(records.join(format!("{id}.json")).try_exists(), Ok(false))
    });
}

fn forget_those(private: &Path, goes: &dyn Fn(&str) -> bool) {
    let folder = plugin_secrets_noted(private);
    let Ok(all) = std::fs::read_dir(&folder) else {
        return;
    };
    for one in all.flatten() {
        let name = one.file_name();
        let Some(id) = name.to_str().and_then(|name| name.strip_suffix(".json")) else {
            continue;
        };
        if !goes(id) {
            continue;
        }
        if let Err(why) = forget(private, id) {
            witness::warn(
                channel::STORE,
                "what a plugin was given to send could not be let go",
                &[("why", Fact::Why(why.to_string()))],
            );
        }
    }
    let _ = std::fs::remove_dir(folder);
}

#[cfg(test)]
pub(crate) fn unreadable_for(private: &Path, id: &str) {
    std::fs::create_dir_all(at(private, id)).unwrap();
}

#[cfg(test)]
#[path = "plugin_secrets_test.rs"]
mod tests;
