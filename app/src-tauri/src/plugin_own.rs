use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::own::{Deleted, Key, StoreDelete, StoreGet, StoreList, StoreSet, Stored};
use tisty_plugin::calls::{Fault, Listed, read as told};
use tisty_plugin::own::{Kept, Own, STORE, value_ok};

use crate::plugin_bridge::{Refused, json};

#[derive(Debug, PartialEq)]
pub enum Asked {
    Get(String),
    Set(String, Value),
    Delete(String),
    Keys,
}

// One writer at a time: four calls of one plugin run at once, and a read-change-write must not lose another's change.
static WRITING: Mutex<()> = Mutex::new(());

// Decided before anything is read, from the call alone.
pub fn asked(method: Method, args: &Value) -> Result<Asked, Fault> {
    Ok(match method {
        Method::StoreGet => Asked::Get(told::<StoreGet>(args)?.key.0),
        Method::StoreSet => {
            let StoreSet { key, value } = told(args)?;
            if !value_ok(&value) {
                return Err(Fault::invalid("value"));
            }
            Asked::Set(key.0, value)
        }
        Method::StoreDelete => Asked::Delete(told::<StoreDelete>(args)?.key.0),
        Method::StoreList => {
            told::<StoreList>(args)?;
            Asked::Keys
        }
        _ => return Err(Refused::Unknown.into()),
    })
}

pub fn file(private: &Path, id: &str) -> PathBuf {
    private.join(STORE).join(format!("{id}.json"))
}

// A removed plugin takes its store with it: another plugin given the same id later must find it empty.
pub fn forget(private: &Path, id: &str) -> std::io::Result<()> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    match std::fs::remove_file(file(private, id)) {
        Err(why) if why.kind() != std::io::ErrorKind::NotFound => Err(why),
        _ => Ok(()),
    }
}

fn read(at: &Path) -> Own {
    std::fs::read(at)
        .map(|bytes| Own::read(&bytes))
        .unwrap_or_default()
}

fn kept(at: &Path, own: &Own) -> std::io::Result<()> {
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let incoming = at.with_extension("json.incoming");
    std::fs::write(&incoming, own.written())?;
    std::fs::rename(incoming, at)
}

fn refused(why: Kept) -> Refused {
    match why {
        Kept::Invalid => Refused::Invalid,
        Kept::Full => Refused::Full,
    }
}

pub fn answered(private: &Path, id: &str, asked: Asked) -> Result<Value, Refused> {
    let at = file(private, id);
    match asked {
        Asked::Get(key) => {
            let own = read(&at);
            let value = own.get(&key).map_err(refused)?.cloned();
            json(&Stored {
                value: value.unwrap_or_default(),
            })
        }
        Asked::Keys => {
            let own = read(&at);
            let keys = own.keys().into_iter().map(|key| Key(key.to_owned()));
            json(&Listed::whole(keys.collect()))
        }
        Asked::Set(key, value) => {
            let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
            let mut own = read(&at);
            own.set(&key, value).map_err(refused)?;
            kept(&at, &own).map_err(|_| Refused::Failed)?;
            Ok(Value::Null)
        }
        Asked::Delete(key) => {
            let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
            let mut own = read(&at);
            let deleted = own.delete(&key).map_err(refused)?;
            if deleted {
                kept(&at, &own).map_err(|_| Refused::Failed)?;
            }
            json(&Deleted { deleted })
        }
    }
}

#[cfg(test)]
#[path = "plugin_own_test.rs"]
mod tests;
