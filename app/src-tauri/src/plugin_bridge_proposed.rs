use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents::invisible;
use tisty_core::api::syncing::linked::{self as files, Fault};
use tisty_plugin::bridge::holds;
use tisty_plugin::manifest::hidden_or_reordering;
use tisty_plugin::record::Installed;
use tisty_plugin::targets::{self, Bases};

use super::lacks::Doors;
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
    /// Whether the plugin wrote it before, with a yes.
    led: bool,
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
            (_, was, will) if was == will => "adopts",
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
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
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
        /// The lines end another way too, beside what changes in them.
        endings: bool,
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
    let change = worked_out(words, asked, bases, true)?;
    // One that already says so and is not the plugin's is asked for too: to answer at once would tell it what is there.
    if change.was == change.will && change.led {
        settled(words, &change)?;
        return Ok(Looked::Settled);
    }
    let side = |bytes: &Option<Vec<u8>>| bytes.clone().unwrap_or_default();
    let (was, will) = (side(&change.was), side(&change.will));
    // Too much of the plugin's own words is said so; too much in the file, or in a copy of it, is not.
    let own = matches!(change.asked.wish, Wish::Write { .. });
    if own && too_long(&will) {
        return Err(Refused::TooBig);
    }
    if too_long(&was) || too_long(&will) {
        return Err(Refused::Unfit);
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
        only_endings: change.will.is_some()
            && was != will
            && ended_alike(&was) == ended_alike(&will),
        endings: ends_of(&was)
            .zip(ends_of(&will))
            .is_some_and(|(was, will)| was != will),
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
    // Before the ticket is taken, so one that `disown` took away meanwhile is missing here.
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let id = &words.record().id;
    let waiting = || WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, shown) = waiting()
        .remove(id)
        .filter(|(one, _)| one == ticket)
        .ok_or(Refused::Missing)?;
    let takes = shown.asked.wish == Wish::Take;
    let done = match worked_out(words, shown.asked.clone(), bases, false) {
        Ok(now) if now == shown => put(words, &shown),
        Ok(_) => Err(Refused::Changed),
        Err(why) => Err(why),
    };
    // A file held for a moment by another program: the same yes may be given again.
    if done == Err(Refused::Failed) {
        waiting()
            .entry(id.clone())
            .or_insert_with(|| (ticket.to_owned(), shown));
    }
    done.map(|()| takes)
}

/// A plugin taken away leaves its files and the copies of what they replaced, but is no longer their author, and what
/// it had waiting for a yes is gone.
pub fn disown(private: &Path, plugin: &str) {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(plugin);
    led::disown(private, plugin);
}

// `hushed` for the look, which the plugin hears of: whatever is wrong with the file there is told in one same word.
fn worked_out(
    words: &Words<'_>,
    asked: Asked,
    bases: &Bases<'_>,
    hushed: bool,
) -> Result<Change, Refused> {
    let (folder, book) = book(words)?;
    let (base, at) = placed(words.record(), &asked, bases)?;
    // Told of the folder, never of the file: what is wrong with that one stays in the same word as anything else.
    let within = at.parent().unwrap_or(&at);
    if let Some(lacks) = Doors::here(&words.paths().private()).lacking(bases.home, within) {
        return Err(Refused::Lacks(lacks));
    }
    let led = book.doc(&at).is_some();
    let doc = match &asked.wish {
        Wish::Write { doc } => Some(doc.clone()),
        // Any other file was never the plugin's: it may neither take it away nor learn of it, so the disk is not read.
        _ => Some(book.doc(&at).ok_or(Refused::Unfit)?.to_owned()),
    };
    let spot = spot(words.record(), (base, at), &book, bases)?;
    let disk = files::on_disk(&spot.at).map_err(|why| match hushed {
        true => Refused::Unfit,
        false => refused(why),
    })?;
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
            let now = disk.as_deref().ok_or(Refused::Unfit)?;
            let (was, will) = words.taken(named, now)?;
            (Some(was), Some(will))
        }
    };
    Ok(Change {
        asked,
        spot,
        doc,
        led,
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

fn spot(
    record: &Installed,
    named: (PathBuf, PathBuf),
    book: &Book,
    bases: &Bases<'_>,
) -> Result<Spot, Refused> {
    // A file already written keeps the spelling it was written under: its copies are shelved by it.
    let (base, at) = book
        .spelled(&named.1)
        .and_then(|old| targets::spelled(&record.linked, old, bases))
        .and_then(|said| targets::unspelled(&said, bases))
        .unwrap_or(named);
    let root = app_folder(base.clone(), &at, bases);
    if linked_on_the_way(&base, &at, bases) || files::escapes(&root, &at) {
        return Err(Refused::Unfit);
    }
    Ok(Spot { root, at })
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
    // One that already said so without the plugin is not its file: nobody said yes to that.
    if book.doc(&change.spot.at).is_none() {
        return Ok(());
    }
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
    let seen = change.disk.as_deref().map(files::printed);
    match (&change.asked.wish, &change.will) {
        (Wish::Take, Some(body)) => {
            let was = change.was.as_deref().unwrap_or_default();
            words.take(change.doc.as_deref().unwrap_or_default(), was, body)?;
        }
        // Only the plugin's word over it is new.
        (_, Some(_)) if change.was == change.will => {}
        (_, Some(bytes)) => {
            files::write_over(&folder, at, bytes, Some(&seen)).map_err(refused)?;
        }
        (_, None) => {
            files::remove(&folder, &mut book, root, at, Some(&seen)).map_err(refused)?;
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

// What hides or reorders itself, and what is no text, is spelled out, the mark that spells it too: a line never reads
// as another than the one written.
pub fn plain_to_see(bytes: &[u8]) -> Vec<u8> {
    let mut out = String::with_capacity(bytes.len());
    for piece in bytes.utf8_chunks() {
        let mut chars = piece.valid().chars().peekable();
        while let Some(c) = chars.next() {
            let ends_a_line = c == '\r' && chars.peek() == Some(&'\n');
            if matches!(c, '\n' | '\t') || ends_a_line || !unseen(c) {
                out.push(c);
            } else {
                out.push_str(&format!("⟨U+{:04X}⟩", u32::from(c)));
            }
        }
        for byte in piece.invalid() {
            out.push_str(&format!("⟨0x{byte:02X}⟩"));
        }
    }
    out.into_bytes()
}

fn unseen(c: char) -> bool {
    c == '⟨' || c.is_control() || invisible(c) || hidden_or_reordering(c)
}

// Whether some line ends in CRLF, and some in LF alone; None for one with no line ended.
fn ends_of(bytes: &[u8]) -> Option<(bool, bool)> {
    let before = |at: usize| at.checked_sub(1).and_then(|one| bytes.get(one));
    let mut ends = (false, false);
    for (at, _) in bytes.iter().enumerate().filter(|(_, byte)| **byte == b'\n') {
        match before(at) {
            Some(b'\r') => ends.0 = true,
            _ => ends.1 = true,
        }
    }
    (ends.0 || ends.1).then_some(ends)
}

// The same words whatever ends their lines, the last one included.
pub fn ended_alike(bytes: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() + 1);
    for &byte in bytes {
        if byte == b'\n' && out.last() == Some(&b'\r') {
            out.pop();
        }
        out.push(byte);
    }
    if !out.is_empty() && out.last() != Some(&b'\n') {
        out.push(b'\n');
    }
    out
}

#[cfg(test)]
#[path = "plugin_bridge_proposed_test.rs"]
mod tests;

#[cfg(test)]
#[path = "plugin_bridge_resolved_test.rs"]
mod resolving;
