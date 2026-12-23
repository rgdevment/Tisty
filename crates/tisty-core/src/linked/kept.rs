use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Fault;

pub const KEPT_AT_MOST: usize = 20;
// The first backup is the file as it was before Tisty first wrote over it, so the cap never takes it.
const PINNED: u64 = 1;
const SHELVES: &str = "kept";
const WHERE: &str = "where.txt";
const DIGITS: usize = 10;
const FROM: &str = "from";
const NOW: &str = "now.from";
const LOST: &str = "now.lost";

/// The documents a text came from; `None` when nobody can tell.
pub type Origin = Option<BTreeSet<String>>;

#[derive(Serialize, Deserialize)]
struct Note {
    /// The bytes it speaks of: an older Tisty numbers a copy of its own over a note it knows nothing of.
    #[serde(default)]
    print: String,
    docs: Origin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub n: u64,
    pub bytes: u64,
    pub pinned: bool,
    /// When the copy was kept, from its file; `n` alone orders copies when this is missing.
    pub at: Option<jiff::Timestamp>,
}

// Each file has its shelf under `base`, named by the print of its path.
fn shelf(base: &Path, at: &Path) -> PathBuf {
    let named = crate::attach::printed(at.to_string_lossy().as_bytes());
    base.join(SHELVES).join(&named[..24])
}

// What a file came from is one note whichever way its name is spelled, where the file system folds case.
fn resting(base: &Path, at: &Path) -> PathBuf {
    shelf(base, Path::new(&super::path_key(at)))
}

fn numbered(shelf: &Path) -> Vec<u64> {
    let mut all: Vec<u64> = std::fs::read_dir(shelf)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|one| one.file_name().to_str()?.parse().ok())
        .collect();
    all.sort_unstable();
    all
}

fn note_of(shelf: &Path, n: u64) -> PathBuf {
    shelf.join(format!("{n:0DIGITS$}.{FROM}"))
}

fn noted(at: &Path, print: &str, docs: &Origin) -> Result<(), Fault> {
    let note = Note {
        print: print.to_string(),
        docs: docs.clone(),
    };
    let said = serde_json::to_vec(&note).map_err(|why| Fault::Io(why.to_string()))?;
    crate::store::write_atomic(at, &said)?;
    let _ = crate::paths::ours_alone(at);
    Ok(())
}

/// Says which documents the file as it stands came from, for the copies kept of it from here on to carry; or, when that
/// cannot be written, that nobody can tell, so an older note never speaks for it.
pub fn say_from(base: &Path, at: &Path, docs: &Origin) -> Result<(), Fault> {
    say_anew(base, at, docs).or_else(|why| {
        let lost = resting(base, at).join(LOST);
        crate::store::write_atomic(&lost, b"").map_err(|_| why)
    })
}

/// The same where a note must not stop a write: with none left behind, nobody can tell either.
pub fn say_or_drop(base: &Path, at: &Path, docs: &Origin) -> Result<(), Fault> {
    say_from(base, at, docs).or_else(|why| dropped(&resting(base, at).join(NOW), why))
}

/// The same once what is noted already tells too much: when it fails, that stays.
pub fn say_anew(base: &Path, at: &Path, docs: &Origin) -> Result<(), Fault> {
    let rest = resting(base, at);
    std::fs::create_dir_all(&rest)?;
    let _ = crate::paths::ours_alone(&rest);
    noted(&rest.join(NOW), "", docs)?;
    let _ = std::fs::remove_file(rest.join(LOST));
    Ok(())
}

fn dropped(note: &Path, why: Fault) -> Result<(), Fault> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match std::fs::remove_file(note) {
        Err(e) if !matches!(e.kind(), NotFound | NotADirectory) => Err(why),
        _ => Ok(()),
    }
}

/// What was last said of the file, or `None` with nothing said. A note lost or unreadable says that nobody can tell.
pub fn said_from(base: &Path, at: &Path) -> Option<Origin> {
    let rest = resting(base, at);
    if rest.join(LOST).exists() {
        return Some(None);
    }
    match std::fs::read(rest.join(NOW)) {
        Ok(said) => Some(serde_json::from_slice(&said).map_or(None, |note: Note| note.docs)),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => Some(None),
    }
}

/// Which documents a copy that reads `bytes` came from. One kept before copies said so has nobody to tell.
pub fn kept_from(base: &Path, at: &Path, n: u64, bytes: &[u8]) -> Origin {
    let said = std::fs::read(note_of(&shelf(base, at), n)).ok()?;
    let note: Note = serde_json::from_slice(&said).ok()?;
    (note.print == crate::attach::printed(bytes))
        .then_some(note.docs)
        .flatten()
}

// A note whose copy the cap took, or an older Tisty did, speaks of nothing any more.
fn swept(shelf: &Path) {
    for one in std::fs::read_dir(shelf).into_iter().flatten().flatten() {
        let at = one.path();
        let numbers = at.file_stem().is_some_and(|name| {
            name.to_str()
                .is_some_and(|name| name.parse::<u64>().is_ok())
        });
        if numbers
            && at.extension().is_some_and(|ends| ends == FROM)
            && !at.with_extension("").exists()
        {
            let _ = std::fs::remove_file(at);
        }
    }
}

pub fn keep(base: &Path, at: &Path, bytes: &[u8]) -> Result<u64, Fault> {
    let shelf = shelf(base, at);
    std::fs::create_dir_all(&shelf)?;
    let _ = crate::paths::ours_alone(&shelf);
    crate::store::write_atomic(&shelf.join(WHERE), at.to_string_lossy().as_bytes())?;
    let was = numbered(&shelf);
    // A write tried again over a locked file would push real backups out of the cap with copies. The same words stay
    // with what was said of them first.
    if let Some(&last) = was.last()
        && std::fs::read(shelf.join(format!("{last:0DIGITS$}"))).is_ok_and(|kept| kept == bytes)
    {
        return Ok(last);
    }
    let mut n = was.last().map_or(PINNED, |last| last + 1);
    if let Some(docs) = &said_from(base, at) {
        let print = crate::attach::printed(bytes);
        let told = |note: &Path| noted(note, &print, docs).or_else(|why| dropped(note, why));
        // A note left by a try that failed, and held by another program, never speaks for this copy.
        if told(&note_of(&shelf, n)).is_err() {
            n += 1;
            told(&note_of(&shelf, n))?;
        }
    }
    let into = shelf.join(format!("{n:0DIGITS$}"));
    crate::store::write_atomic(&into, bytes)?;
    let _ = crate::paths::ours_alone(&into);
    let capped: Vec<u64> = numbered(&shelf)
        .into_iter()
        .filter(|one| *one != PINNED)
        .collect();
    for old in &capped[..capped.len().saturating_sub(KEPT_AT_MOST)] {
        let _ = std::fs::remove_file(shelf.join(format!("{old:0DIGITS$}")));
    }
    swept(&shelf);
    Ok(n)
}

pub fn kept(base: &Path, at: &Path) -> Vec<Kept> {
    let shelf = shelf(base, at);
    numbered(&shelf)
        .into_iter()
        .rev()
        .filter_map(|n| {
            let meta = std::fs::metadata(shelf.join(format!("{n:0DIGITS$}"))).ok()?;
            let at = meta
                .modified()
                .ok()
                .and_then(|when| jiff::Timestamp::try_from(when).ok());
            Some(Kept {
                n,
                bytes: meta.len(),
                pinned: n == PINNED,
                at,
            })
        })
        .collect()
}

pub fn read_kept(base: &Path, at: &Path, n: u64) -> Result<Vec<u8>, Fault> {
    std::fs::read(shelf(base, at).join(format!("{n:0DIGITS$}"))).map_err(|_| Fault::NoSuchBackup)
}
