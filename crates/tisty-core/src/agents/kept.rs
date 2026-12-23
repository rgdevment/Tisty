use std::collections::BTreeSet;
use std::path::Path;

use super::{Ledger, Refused, Target};

pub use crate::linked::{KEPT_AT_MOST, Kept, Origin};

// AGENTS keeps its backups under its own folder of Tisty's data, as it always did.
pub(super) fn keep(data: &Path, at: &Path, bytes: &[u8], from: &Origin) -> Result<u64, Refused> {
    crate::linked::keep(&super::folder(data), at, bytes, Some(from)).map_err(Refused::from)
}

pub fn kept(data: &Path, at: &Path) -> Vec<Kept> {
    crate::linked::kept(&super::folder(data), at)
}

pub fn read_kept(data: &Path, at: &Path, n: u64) -> Result<Vec<u8>, Refused> {
    crate::linked::read_kept(&super::folder(data), at, n).map_err(Refused::from)
}

/// Which documents copy `n` of a file, that reads `bytes`, came from.
pub fn kept_from(data: &Path, at: &Path, n: u64, bytes: &[u8]) -> Origin {
    crate::linked::kept_from(&super::folder(data), at, n, bytes)
}

/// Which documents a file that reads `bytes` came from, or `None` when nobody can tell.
pub fn from_now(data: &Path, ledger: &Ledger, target: &Target, bytes: &[u8]) -> Origin {
    if !target.agents_own() && untold(data, ledger, &target.at, bytes) {
        return None;
    }
    gathered(data, ledger, &target.at, target.files(), bytes)
}

/// The same for the agent's own file, where Tisty puts a line that holds no document's words.
pub(super) fn from_own(data: &Path, ledger: &Ledger, at: &Path, bytes: &[u8]) -> Origin {
    gathered(data, ledger, at, std::iter::empty(), bytes)
}

fn gathered<'a>(
    data: &Path,
    ledger: &Ledger,
    at: &Path,
    placed: impl Iterator<Item = &'a str>,
    bytes: &[u8],
) -> Origin {
    let noted = recorded(ledger, at);
    let mut docs: BTreeSet<String> = ledger.applied_at(noted).map(str::to_string).collect();
    if !as_written(ledger, noted, bytes) {
        docs.extend(placed.map(str::to_string));
        if let Some(said) = said_from(data, at) {
            docs.extend(said?);
        }
    }
    docs.retain(|file| !super::builtin(file));
    Some(docs)
}

fn untold(data: &Path, ledger: &Ledger, at: &Path, bytes: &[u8]) -> bool {
    let noted = recorded(ledger, at);
    if ledger.unproven(noted) {
        return true;
    }
    if as_written(ledger, noted, bytes) {
        return false;
    }
    let recorded = ledger.written(noted).is_some() || ledger.applied_at(noted).next().is_some();
    let copies = kept(data, at);
    // With no note, only a file Tisty never touched is known; an earlier Tisty puts a copy back without a word too.
    ((recorded || !copies.is_empty()) && said_from(data, at).is_none())
        || copies.iter().any(|one| {
            one.bytes == bytes.len() as u64
                && read_kept(data, at, one.n).is_ok_and(|kept| kept == bytes)
                && kept_from(data, at, one.n, bytes).is_none()
        })
}

fn as_written(ledger: &Ledger, at: &Path, bytes: &[u8]) -> bool {
    ledger.written(at) == Some(crate::attach::printed(bytes).as_str())
}

// Windows and macOS keep `Voice` and `voice` in one file, so a record under the other spelling is of this one.
fn recorded<'a>(ledger: &'a Ledger, at: &'a Path) -> &'a Path {
    if ledger.written(at).is_some() {
        return at;
    }
    let mut all = ledger.written_files().map(|(one, _)| one);
    all.find(|one| super::same_file(one, at)).unwrap_or(at)
}

pub(super) fn said_from(data: &Path, at: &Path) -> Option<Origin> {
    crate::linked::said_from(&super::folder(data), at)
}

pub(super) fn say_from(data: &Path, at: &Path, docs: &Origin) -> Result<(), Refused> {
    crate::linked::say_from(&super::folder(data), at, docs).map_err(Refused::from)
}

pub(super) fn say_or_drop(data: &Path, at: &Path, docs: &Origin) -> Result<(), Refused> {
    crate::linked::say_or_drop(&super::folder(data), at, docs).map_err(Refused::from)
}

/// The file holds the words of these documents alone now; a note that cannot say so still says more than there is.
pub(super) fn say_anew(data: &Path, at: &Path, docs: &Origin) {
    let _ = crate::linked::say_anew(&super::folder(data), at, docs);
}

/// A file still as Tisty wrote it, with no note that names its documents, gets the one it lost or never had.
pub(super) fn say_unsaid(data: &Path, target: &Target) {
    if !target.agents_own() && !matches!(said_from(data, &target.at), Some(Some(_))) {
        say_anew(data, &target.at, &target.origin());
    }
}

pub(super) fn either(one: &Origin, other: &Origin) -> Origin {
    Some(one.as_ref()? | other.as_ref()?)
}

/// Tisty took the file away, so whatever is made there later holds the words of none of its documents.
pub(super) fn say_gone(data: &Path, at: &Path) {
    say_anew(data, at, &Some(BTreeSet::new()));
}

#[cfg(test)]
#[path = "kept_test.rs"]
mod tests;
