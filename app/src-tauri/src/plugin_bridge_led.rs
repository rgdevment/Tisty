use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tisty_core::api::syncing::linked::{self, Fault, Stand};
use tisty_plugin::targets::{self, Bases};

use super::Refused;
use super::linked::linked_on_the_way;

// Beside the plugin's own store, so it never travels with the data: what was written here says nothing elsewhere.
const FOLDER: &str = "addon-linked";
const BOOK: &str = "book.json";

/// What a plugin wrote outside Tisty with the person's yes: the print of the bytes, and the document they came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Led {
    pub print: String,
    pub doc: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    machine: String,
    #[serde(default)]
    files: BTreeMap<PathBuf, Led>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Said {
    Unwritten,
    Synced,
    Outside { mine: bool, gone: bool },
    Linked,
    Unreadable { why: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Backup {
    pub n: u64,
    pub bytes: u64,
    pub pinned: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    pub path: String,
    pub doc: Option<String>,
    pub said: Said,
    pub kept: Vec<Backup>,
}

pub fn folder(private: &Path, plugin: &str) -> PathBuf {
    private.join(FOLDER).join(plugin)
}

impl Book {
    // The configuration may be copied to another computer, where nothing in this book was written.
    pub fn open(folder: &Path, here: &str) -> Self {
        std::fs::read(folder.join(BOOK))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|book| !here.is_empty() && book.machine == here)
            .unwrap_or_else(|| Self {
                machine: here.to_owned(),
                files: BTreeMap::new(),
            })
    }

    // With the path as it was written: its copies are kept under that spelling, whatever case a call names it in.
    fn led(&self, at: &Path) -> Option<(&Path, &Led)> {
        self.files
            .iter()
            .find(|(one, _)| linked::same_file(one, at))
            .map(|(one, led)| (one.as_path(), led))
    }
}

/// Where the files a plugin wrote stand, or the one it names: never a word, a size or a print of what the disk holds.
pub fn status(
    folder: &Path,
    book: &Book,
    approved: &[String],
    said: Option<&str>,
    bases: &Bases<'_>,
    stopped: &dyn Fn() -> bool,
) -> Result<Vec<Status>, Refused> {
    let asked = match said {
        Some(said) => {
            let (_, at) = targets::unspelled(said, bases).ok_or(Refused::Invalid)?;
            if !targets::allows(approved, &at, bases) {
                return Err(Refused::Unapproved);
            }
            vec![at]
        }
        None => book.files.keys().cloned().collect(),
    };
    let mut told: Vec<Status> = asked
        .iter()
        .take_while(|_| !stopped())
        .filter_map(|at| one(folder, book, approved, at, bases))
        .collect();
    told.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(told)
}

// A name the person no longer approves is left out, as any other the plugin may not reach.
fn one(
    folder: &Path,
    book: &Book,
    approved: &[String],
    at: &Path,
    bases: &Bases<'_>,
) -> Option<Status> {
    let path = targets::spelled(approved, at, bases)?;
    let led = book.led(at);
    let kept = match led {
        Some((written, _)) => linked::kept(folder, written)
            .into_iter()
            .map(Backup::of)
            .collect(),
        None => Vec::new(),
    };
    Some(Status {
        said: led.map_or(Said::Unwritten, |(_, led)| weighed(led, &path, bases)),
        doc: led.map(|(_, led)| led.doc.clone()),
        path,
        kept,
    })
}

// Read from the base as it is spelled today: one spelled with another case in the book is no link.
fn weighed(led: &Led, path: &str, bases: &Bases<'_>) -> Said {
    let Some((root, at)) = targets::unspelled(path, bases) else {
        return Said::Unreadable { why: "unreadable" };
    };
    if linked_on_the_way(&root, &at, bases) {
        return Said::Linked;
    }
    let now = match linked::on_disk(&at) {
        Ok(now) => now,
        Err(Fault::TooBig) => return Said::Unreadable { why: "too-big" },
        Err(_) => return Said::Unreadable { why: "unreadable" },
    };
    match linked::weigh(Some(&led.print), &led.print, now) {
        Stand::UpToDate | Stand::Agreed | Stand::Write => Said::Synced,
        Stand::Gone => Said::Outside {
            mine: false,
            gone: true,
        },
        Stand::Outside { .. } | Stand::Both { .. } => Said::Outside {
            mine: true,
            gone: false,
        },
    }
}

impl Backup {
    fn of(one: linked::Kept) -> Self {
        Self {
            n: one.n,
            bytes: one.bytes,
            pinned: one.pinned,
            when: one.at.map(|when| when.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "plugin_bridge_led_test.rs"]
mod tests;
