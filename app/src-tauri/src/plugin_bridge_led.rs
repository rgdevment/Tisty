use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tisty_core::api::syncing::linked::{self, Fault, Stand};
use tisty_plugin::targets::{self, Bases};

use super::Refused;
use super::lacks::Doors;
use super::linked::linked_on_the_way;
use super::proposed::ended_alike;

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
    Pending,
    Both,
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

pub fn names(private: &Path, here: &str, doc: &str) -> bool {
    let Ok(plugins) = std::fs::read_dir(private.join(FOLDER)) else {
        return false;
    };
    plugins.flatten().any(|one| {
        let book = Book::open(&one.path(), here);
        book.files.values().any(|led| led.doc == doc)
    })
}

pub fn disown(private: &Path, plugin: &str) {
    let _ = std::fs::remove_file(folder(private, plugin).join(BOOK));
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

    pub fn spelled(&self, at: &Path) -> Option<&Path> {
        self.led(at).map(|(one, _)| one)
    }

    pub fn doc(&self, at: &Path) -> Option<&str> {
        self.led(at).map(|(_, led)| led.doc.as_str())
    }

    pub fn note(&mut self, at: &Path, bytes: &[u8], doc: &str) {
        self.drop(at);
        let led = Led {
            print: linked::printed(bytes),
            doc: doc.to_owned(),
        };
        self.files.insert(at.to_path_buf(), led);
    }

    pub fn drop(&mut self, at: &Path) {
        self.files.retain(|one, _| !linked::same_file(one, at));
    }

    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        let _ = tisty_core::paths::ours_alone(folder);
        let bytes = serde_json::to_vec_pretty(self)?;
        tisty_core::store::write_atomic(&folder.join(BOOK), &bytes)
            .map_err(|why| std::io::Error::other(why.to_string()))
    }
}

impl linked::Book for Book {
    fn written(&self, at: &Path) -> Option<&str> {
        self.led(at).map(|(_, led)| led.print.as_str())
    }

    fn settle(&mut self, at: &Path, bytes: &[u8]) {
        let doc = self.doc(at).unwrap_or_default().to_owned();
        self.note(at, bytes, &doc);
    }

    fn forget(&mut self, at: &Path) {
        self.drop(at);
    }
}

pub struct Asked<'a> {
    pub approved: &'a [String],
    pub said: Option<&'a str>,
    /// What its document would be written as there now, when that can be told.
    pub want: &'a dyn Fn(&str, &Path) -> Option<Vec<u8>>,
    pub doors: &'a Doors,
}

/// Where the files a plugin wrote stand, or the one it names: never a word, a size or a print of what the disk holds.
pub fn status(
    folder: &Path,
    book: &Book,
    asked: &Asked<'_>,
    bases: &Bases<'_>,
    stopped: &dyn Fn() -> bool,
) -> Result<Vec<Status>, Refused> {
    let files = match asked.said {
        Some(said) => {
            let (_, at) = targets::unspelled(said, bases).ok_or(Refused::Invalid)?;
            if !targets::allows(asked.approved, &at, bases) {
                return Err(Refused::Unapproved);
            }
            vec![at]
        }
        None => book.files.keys().cloned().collect(),
    };
    let mut told: Vec<Status> = files
        .iter()
        .take_while(|_| !stopped())
        .filter_map(|at| one(folder, book, asked, at, bases))
        .collect();
    told.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(told)
}

// A name the person no longer approves is left out, as any other the plugin may not reach.
fn one(
    folder: &Path,
    book: &Book,
    asked: &Asked<'_>,
    at: &Path,
    bases: &Bases<'_>,
) -> Option<Status> {
    let path = targets::spelled(asked.approved, at, bases)?;
    let led = book.led(at);
    let kept = match led {
        Some((written, _)) => linked::kept(folder, written)
            .into_iter()
            .map(Backup::of)
            .collect(),
        None => Vec::new(),
    };
    Some(Status {
        said: led.map_or(Said::Unwritten, |(_, led)| {
            weighed(led, &path, asked, bases)
        }),
        doc: led.map(|(_, led)| led.doc.clone()),
        path,
        kept,
    })
}

// Read from the base as it is spelled today: one spelled with another case in the book is no link.
fn weighed(led: &Led, path: &str, asked: &Asked<'_>, bases: &Bases<'_>) -> Said {
    let Some((root, at)) = targets::unspelled(path, bases) else {
        return Said::Unreadable { why: "unreadable" };
    };
    let barred = Said::Unreadable { why: "barred" };
    if asked.doors.lacking(bases.home, &at).is_some() {
        return barred;
    }
    if linked_on_the_way(&root, &at, bases) {
        return Said::Linked;
    }
    let now = match linked::on_disk(&at) {
        Ok(now) => now,
        Err(Fault::TooBig) => return Said::Unreadable { why: "too-big" },
        Err(_) if asked.doors.shut(bases.home, &at) => return barred,
        Err(_) => return Said::Unreadable { why: "unreadable" },
    };
    let wanted = (asked.want)(&led.doc, &at);
    let here = wanted
        .as_deref()
        .map_or_else(|| led.print.clone(), linked::printed);
    // One whose words were taken keeps its own line endings and mark: that alone leaves nothing to write.
    let alike = wanted
        .zip(now.as_deref())
        .is_some_and(|(wanted, now)| plain_words(&wanted) == plain_words(now));
    match linked::weigh(Some(&led.print), &here, now) {
        Stand::UpToDate => Said::Synced,
        Stand::Write if alike => Said::Synced,
        Stand::Write => Said::Pending,
        // Told as a file that moved on both sides: that both now say the same is for the person to see, not the plugin.
        Stand::Agreed | Stand::Both { .. } => Said::Both,
        Stand::Gone => Said::Outside {
            mine: false,
            gone: true,
        },
        Stand::Outside { .. } => Said::Outside {
            mine: true,
            gone: false,
        },
    }
}

fn plain_words(bytes: &[u8]) -> Vec<u8> {
    ended_alike(bytes.strip_prefix("\u{feff}".as_bytes()).unwrap_or(bytes))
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
