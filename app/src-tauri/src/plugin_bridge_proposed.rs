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

/// What a plugin asks for, of one file. Never the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// A document's words there.
    Write { doc: String },
    /// The file it wrote taken away.
    Remove,
    /// What the file says now, into the document it was written from.
    Take,
    /// One of the copies kept of it, back over it.
    Restore { n: u64 },
    /// The file left as it stands, and no longer the plugin's.
    Loose,
}

impl Wish {
    fn permission(&self) -> &'static str {
        match self {
            Self::Write { .. } | Self::Remove => "linked.write",
            Self::Take | Self::Restore { .. } | Self::Loose => "linked.resolve",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    path: String,
    wish: Wish,
}

// A change as the person is shown it. Their yes holds for this one alone: worked out again, it must come out the same.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    asked: Asked,
    spot: Spot,
    /// The document whose words go there or come back.
    doc: Option<String>,
    /// What the file holds now, or None when there is none.
    disk: Option<Vec<u8>>,
    /// What changes: the file itself, or the document when its file is taken.
    was: Option<Vec<u8>>,
    will: Option<Vec<u8>>,
}

impl Change {
    fn does(&self) -> &'static str {
        match (&self.asked.wish, &self.was, &self.will) {
            (Wish::Take, _, _) => "takes",
            (Wish::Restore { .. }, _, _) => "restores",
            (_, _, None) => "removes",
            (_, None, Some(_)) => "makes",
            (_, Some(_), Some(_)) => "changes",
        }
    }

    // The same for the same change, so the window knows one the person already said no to.
    fn print(&self) -> String {
        let at = self.spot.at.to_string_lossy();
        let was = self.was.as_deref().map(files::printed).unwrap_or_default();
        let will = self.will.as_deref().map(files::printed).unwrap_or_default();
        files::printed([self.does(), &at, &was, &will].join("\0").as_bytes())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Looked {
    /// Nothing on disk would change, so there is nothing to ask.
    Settled,
    Ask {
        ticket: String,
        print: String,
        at: String,
        title: Option<String>,
        does: &'static str,
        lines: Vec<Line>,
        only_endings: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Spot {
    root: PathBuf,
    at: PathBuf,
}

// One proposal of each plugin waits at most, and a newer one of its own takes its place: another plugin asking
// never undoes the one the person is reading.
static WAITING: Mutex<BTreeMap<String, (String, Change)>> = Mutex::new(BTreeMap::new());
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

/// The other side of a file that moved: what it says taken in, an earlier copy put back, or the file let go. Writing
/// Tisty's words over it again is a proposal like any other.
pub fn resolving(args: &Value) -> Result<Asked, Refused> {
    let path = text_arg(args, "path")?.ok_or(Refused::Invalid)?.to_owned();
    let n = &args["n"];
    let wish = match text_arg(args, "do")? {
        Some("take") if n.is_null() => Wish::Take,
        Some("loose") if n.is_null() => Wish::Loose,
        Some("restore") => Wish::Restore {
            n: n.as_u64().ok_or(Refused::Invalid)?,
        },
        _ => return Err(Refused::Invalid),
    };
    Ok(Asked { path, wish })
}

/// What the window shows the person before anything is written. The plugin is never given this.
pub fn look(words: &Words<'_>, asked: Asked) -> Result<Looked, Refused> {
    with_bases_here(|bases| look_in(words, asked, bases))
}

fn look_in(words: &Words<'_>, asked: Asked, bases: &Bases<'_>) -> Result<Looked, Refused> {
    if asked.wish == Wish::Loose {
        let_go(words, &asked, bases)?;
        return Ok(Looked::Settled);
    }
    let change = worked_out(words, asked, bases)?;
    if change.was == change.will {
        settled(words, &change)?;
        return Ok(Looked::Settled);
    }
    let side = |bytes: &Option<Vec<u8>>| bytes.clone().unwrap_or_default();
    let (was, will) = (side(&change.was), side(&change.will));
    if too_long(&was) || too_long(&will) {
        return Err(Refused::TooBig);
    }
    let lines = compared(&plain_to_see(&was), &plain_to_see(&will));
    let ticket = ulid::Ulid::generate().to_string();
    let looked = Looked::Ask {
        ticket: ticket.clone(),
        print: change.print(),
        at: change.spot.at.to_string_lossy().into_owned(),
        title: match &change.asked.wish {
            Wish::Write { doc } => words.title(doc),
            Wish::Take => change.doc.as_deref().and_then(|doc| words.title(doc)),
            _ => None,
        },
        does: change.does(),
        only_endings: lines.iter().all(|one| one.side == "same"),
        lines,
    };
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(words.record().id.clone(), (ticket, change));
    Ok(looked)
}

/// The person said yes to what that ticket showed. Everything is judged again, and anything that moved refuses.
/// Whether a document changed, for the window to read it again.
pub fn write(words: &Words<'_>, ticket: &str) -> Result<bool, Refused> {
    with_bases_here(|bases| write_in(words, ticket, bases))
}

fn write_in(words: &Words<'_>, ticket: &str, bases: &Bases<'_>) -> Result<bool, Refused> {
    let (_, shown) = WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&words.record().id)
        .filter(|(one, _)| one == ticket)
        .ok_or(Refused::Missing)?;
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    if worked_out(words, shown.asked.clone(), bases)? != shown {
        return Err(Refused::Changed);
    }
    put(words, &shown)?;
    Ok(shown.asked.wish == Wish::Take)
}

fn worked_out(words: &Words<'_>, asked: Asked, bases: &Bases<'_>) -> Result<Change, Refused> {
    let spot = spot(words.record(), &asked, bases)?;
    let disk = files::on_disk(&spot.at).map_err(refused)?;
    let (folder, book) = book(words)?;
    let doc = match &asked.wish {
        Wish::Write { doc } => Some(doc.clone()),
        // Any other file was never the plugin's: it may neither take it away nor learn of it.
        _ => Some(book.doc(&spot.at).ok_or(Refused::Unfit)?.to_owned()),
    };
    let named = doc.as_deref().unwrap_or_default();
    let (was, will) = match &asked.wish {
        Wish::Write { doc } => (disk.clone(), Some(words.wanted(doc, &spot.at)?)),
        Wish::Remove | Wish::Loose => (disk.clone(), None),
        Wish::Restore { n } => {
            let written = book.spelled(&spot.at).ok_or(Refused::Unfit)?;
            let copy = files::read_kept(&folder, written, *n).map_err(refused)?;
            (disk.clone(), Some(copy))
        }
        Wish::Take => {
            let now = disk.as_deref().ok_or(Refused::Missing)?;
            let (was, will) = words.taken(named, now)?;
            (Some(was), Some(will))
        }
    };
    Ok(Change {
        asked,
        spot,
        doc,
        disk,
        was,
        will,
    })
}

// Nothing on disk is read or touched, so it goes even when the file now is a link or too large.
fn let_go(words: &Words<'_>, asked: &Asked, bases: &Bases<'_>) -> Result<(), Refused> {
    let (_, at) = placed(words.record(), asked, bases)?;
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let (folder, mut book) = book(words)?;
    if book.doc(&at).is_none() {
        return Err(Refused::Unfit);
    }
    book.drop(&at);
    book.save(&folder).map_err(|_| Refused::Failed)
}

fn placed(
    record: &Installed,
    asked: &Asked,
    bases: &Bases<'_>,
) -> Result<(PathBuf, PathBuf), Refused> {
    if !holds(record, asked.wish.permission()) {
        return Err(Refused::Denied);
    }
    let (base, at) = targets::unspelled(&asked.path, bases).ok_or(Refused::Invalid)?;
    if !targets::allows(&record.linked, &at, bases) {
        return Err(Refused::Unapproved);
    }
    Ok((base, at))
}

fn spot(record: &Installed, asked: &Asked, bases: &Bases<'_>) -> Result<Spot, Refused> {
    let (base, at) = placed(record, asked, bases)?;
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

fn settled(words: &Words<'_>, change: &Change) -> Result<(), Refused> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let (folder, mut book) = book(words)?;
    noted(&mut book, change);
    book.save(&folder).map_err(|_| Refused::Failed)
}

// A copy put back leaves the book as it was: the file then stands as one changed outside, which it is.
fn noted(book: &mut Book, change: &Change) {
    let at = &change.spot.at;
    let doc = change.doc.as_deref().unwrap_or_default();
    match (&change.asked.wish, &change.will, &change.disk) {
        (Wish::Write { .. }, Some(bytes), _) | (Wish::Take, _, Some(bytes)) => {
            book.note(at, bytes, doc);
        }
        (Wish::Restore { .. }, _, _) => {}
        _ => book.drop(at),
    }
}

fn put(words: &Words<'_>, change: &Change) -> Result<(), Refused> {
    let (folder, mut book) = book(words)?;
    let Spot { root, at } = &change.spot;
    if files::escapes(root, at) {
        return Err(Refused::Denied);
    }
    let seen = change.disk.as_deref().map(files::printed);
    match (&change.asked.wish, &change.will) {
        (Wish::Take, Some(body)) => {
            let was = change.was.as_deref().unwrap_or_default();
            words.take(change.doc.as_deref().unwrap_or_default(), was, body)?;
        }
        (_, Some(bytes)) => {
            files::write_over(&folder, at, bytes, Some(&seen)).map_err(refused)?;
        }
        (_, None) => {
            files::remove(&folder, &mut book, root, at).map_err(refused)?;
        }
    }
    noted(&mut book, change);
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
