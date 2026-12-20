use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents::invisible;
use tisty_core::api::syncing::linked::{self as files, Fault};
use tisty_plugin::bridge::holds;
use tisty_plugin::record::Installed;
use tisty_plugin::targets::{self, Bases};

use super::led::{self, Book};
use super::linked::{linked_on_the_way, with_bases_here};
use super::words::Words;
use super::{Refused, text_arg};
use crate::answers::agents_sync::{Line, compared, too_long};

pub const PERMISSION: &str = "linked.write";

/// What a plugin asks for: a document's words there, or the file it wrote taken away. Never the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    Write { doc: String },
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    path: String,
    wish: Wish,
}

// A proposal as the person is shown it. Their yes holds for these bytes over those seen, and for nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
    ticket: String,
    plugin: String,
    asked: Asked,
    at: PathBuf,
    seen: Option<String>,
    wanted: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Looked {
    /// Nothing on disk would change, so there is nothing to ask.
    Settled,
    Ask {
        ticket: String,
        /// The same for the same change, so the window knows one the person already said no to.
        print: String,
        at: String,
        title: Option<String>,
        does: &'static str,
        lines: Vec<Line>,
        only_endings: bool,
    },
}

struct Spot {
    root: PathBuf,
    at: PathBuf,
}

// One proposal of each plugin waits at most, and a newer one of its own takes its place: another plugin asking
// never undoes the one the person is reading.
static WAITING: Mutex<BTreeMap<String, Shown>> = Mutex::new(BTreeMap::new());
static WRITING: Mutex<()> = Mutex::new(());

pub fn asked(args: &Value) -> Result<Asked, Refused> {
    let path = text_arg(args, "path")?.ok_or(Refused::Invalid)?.to_owned();
    let remove = match &args["remove"] {
        Value::Null | Value::Bool(false) => false,
        Value::Bool(true) => true,
        _ => return Err(Refused::Invalid),
    };
    let wish = match (text_arg(args, "doc")?, remove) {
        (Some(doc), false) => Wish::Write {
            doc: doc.to_owned(),
        },
        (None, true) => Wish::Remove,
        _ => return Err(Refused::Invalid),
    };
    Ok(Asked { path, wish })
}

/// What the window shows the person before anything is written. The plugin is never given this.
pub fn look(words: &Words<'_>, asked: Asked) -> Result<Looked, Refused> {
    with_bases_here(|bases| look_in(words, asked, bases))
}

fn look_in(words: &Words<'_>, asked: Asked, bases: &Bases<'_>) -> Result<Looked, Refused> {
    let shown = shown(words, asked, bases)?;
    if shown.seen.as_deref() == shown.wanted.as_deref().map(files::printed).as_deref() {
        settled(words, &shown)?;
        return Ok(Looked::Settled);
    }
    let now = files::on_disk(&shown.at).map_err(refused)?;
    if now.as_deref().map(files::printed) != shown.seen {
        return Err(Refused::Changed);
    }
    let (was, will) = (
        now.unwrap_or_default(),
        shown.wanted.clone().unwrap_or_default(),
    );
    if too_long(&was) || too_long(&will) {
        return Err(Refused::TooBig);
    }
    let lines = compared(&plain_to_see(&was), &plain_to_see(&will));
    let looked = Looked::Ask {
        ticket: shown.ticket.clone(),
        print: files::printed(&[shown.at.to_string_lossy().as_bytes(), &was, &will].join(&0)),
        at: shown.at.to_string_lossy().into_owned(),
        title: match &shown.asked.wish {
            Wish::Write { doc } => words.title(doc),
            Wish::Remove => None,
        },
        does: match (&shown.wanted, &shown.seen) {
            (None, _) => "removes",
            (Some(_), None) => "makes",
            (Some(_), Some(_)) => "changes",
        },
        only_endings: lines.iter().all(|one| one.side == "same"),
        lines,
    };
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(shown.plugin.clone(), shown);
    Ok(looked)
}

/// The person said yes to what that ticket showed. Everything is judged again, and anything that moved refuses.
pub fn write(words: &Words<'_>, ticket: &str) -> Result<(), Refused> {
    with_bases_here(|bases| write_in(words, ticket, bases))
}

fn write_in(words: &Words<'_>, ticket: &str, bases: &Bases<'_>) -> Result<(), Refused> {
    let shown = WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&words.record().id)
        .filter(|one| one.ticket == ticket)
        .ok_or(Refused::Missing)?;
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let spot = spot(words.record(), &shown.asked.path, bases)?;
    let wanted = wanted(words, &shown.asked.wish, &spot.at)?;
    if spot.at != shown.at || wanted != shown.wanted {
        return Err(Refused::Changed);
    }
    put(words, &shown, &spot)
}

fn shown(words: &Words<'_>, asked: Asked, bases: &Bases<'_>) -> Result<Shown, Refused> {
    let spot = spot(words.record(), &asked.path, bases)?;
    let seen = files::on_disk(&spot.at)
        .map_err(refused)?
        .as_deref()
        .map(files::printed);
    if asked.wish == Wish::Remove {
        let (_, book) = book(words)?;
        // It may take away only what it wrote: any other file was never the plugin's.
        if !book.wrote(&spot.at) {
            return Err(Refused::Unfit);
        }
    }
    Ok(Shown {
        ticket: ulid::Ulid::generate().to_string(),
        plugin: words.record().id.clone(),
        wanted: wanted(words, &asked.wish, &spot.at)?,
        asked,
        at: spot.at,
        seen,
    })
}

fn wanted(words: &Words<'_>, wish: &Wish, at: &Path) -> Result<Option<Vec<u8>>, Refused> {
    match wish {
        Wish::Write { doc } => words.wanted(doc, at).map(Some),
        Wish::Remove => Ok(None),
    }
}

fn spot(record: &Installed, said: &str, bases: &Bases<'_>) -> Result<Spot, Refused> {
    if !holds(record, PERMISSION) {
        return Err(Refused::Denied);
    }
    let (base, at) = targets::unspelled(said, bases).ok_or(Refused::Invalid)?;
    if !targets::allows(&record.linked, &at, bases) {
        return Err(Refused::Unapproved);
    }
    if linked_on_the_way(&base, &at, bases) {
        return Err(Refused::Denied);
    }
    Ok(Spot {
        root: app_folder(base, &at, bases),
        at,
    })
}

// Under the home, the first folder is the app's own: an emptied folder goes only below it.
fn app_folder(base: PathBuf, at: &Path, bases: &Bases<'_>) -> PathBuf {
    if bases.home != Some(base.as_path()) {
        return base;
    }
    let first = at
        .strip_prefix(&base)
        .ok()
        .and_then(|rest| rest.components().next())
        .map(|step| base.join(step));
    first.filter(|one| one != at).unwrap_or(base)
}

fn book(words: &Words<'_>) -> Result<(PathBuf, Book), Refused> {
    let folder = led::folder(&words.paths().private(), &words.record().id);
    // Without a name for this computer its book could never be told from another's.
    let here = tisty_core::machine::here().ok_or(Refused::Failed)?;
    let book = Book::open(&folder, &here);
    Ok((folder, book))
}

fn settled(words: &Words<'_>, shown: &Shown) -> Result<(), Refused> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let (folder, mut book) = book(words)?;
    match (&shown.asked.wish, &shown.wanted) {
        (Wish::Write { doc }, Some(bytes)) => book.note(&shown.at, bytes, doc),
        _ => book.drop(&shown.at),
    }
    book.save(&folder).map_err(|_| Refused::Failed)
}

fn put(words: &Words<'_>, shown: &Shown, spot: &Spot) -> Result<(), Refused> {
    let (folder, mut book) = book(words)?;
    if files::escapes(&spot.root, &spot.at) {
        return Err(Refused::Denied);
    }
    match (&shown.asked.wish, &shown.wanted) {
        (Wish::Write { doc }, Some(bytes)) => {
            files::write_over(&folder, &spot.at, bytes, Some(&shown.seen)).map_err(refused)?;
            book.note(&spot.at, bytes, doc);
        }
        _ => {
            let now = files::on_disk(&spot.at).map_err(refused)?;
            if now.as_deref().map(files::printed) != shown.seen {
                return Err(Refused::Changed);
            }
            files::remove(&folder, &mut book, &spot.root, &spot.at).map_err(refused)?;
        }
    }
    // The file is as the person said already: a book left behind only makes the next look settle it.
    if book.save(&folder).is_err() {
        tisty_core::witness::warn(
            tisty_core::witness::channel::WINDOW,
            "a plugin's file was written but its book could not be kept",
            &[],
        );
    }
    Ok(())
}

pub fn refused(why: Fault) -> Refused {
    match why {
        Fault::TooBig => Refused::TooBig,
        Fault::Linked => Refused::Denied,
        Fault::Changed => Refused::Changed,
        Fault::NoSuchBackup => Refused::Missing,
        Fault::Io(_) => Refused::Failed,
    }
}

// What hides or reorders itself is spelled out, so a line never reads as another than the one written.
fn plain_to_see(bytes: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' | '\r' | '\t' => out.push(c),
            c if invisible(c) || c.is_control() => {
                out.push_str(&format!("⟨U+{:04X}⟩", u32::from(c)));
            }
            c => out.push(c),
        }
    }
    out.into_bytes()
}

#[cfg(test)]
#[path = "plugin_bridge_proposed_test.rs"]
mod tests;
