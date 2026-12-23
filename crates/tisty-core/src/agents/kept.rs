use std::path::Path;

use super::{Ledger, Refused, Target};

pub use crate::linked::{KEPT_AT_MOST, Kept, Origin};

// AGENTS keeps its backups under its own folder of Tisty's data, as it always did.
pub(super) fn keep(data: &Path, at: &Path, bytes: &[u8]) -> Result<u64, Refused> {
    crate::linked::keep(&super::folder(data), at, bytes).map_err(Refused::from)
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

/// Which documents a file that reads `bytes` came from: those the ledger says, those written there now, and, until Tisty
/// writes it again, those of the copy put back over it. Tisty's own skills are nobody's words.
pub fn from_now(data: &Path, ledger: &Ledger, target: &Target, bytes: &[u8]) -> Origin {
    let at = &target.at;
    if ledger.unproven(at) {
        return None;
    }
    let mut docs: std::collections::BTreeSet<String> =
        ledger.applied_at(at).map(str::to_string).collect();
    let as_written = ledger.written(at) == Some(crate::attach::printed(bytes).as_str());
    if !as_written {
        docs.extend(target.files().map(str::to_string));
        if let Some(said) = crate::linked::said_from(&super::folder(data), at) {
            docs.extend(said?);
        }
    }
    docs.retain(|file| !super::builtin(file));
    Some(docs)
}

pub(super) fn say_from(data: &Path, at: &Path, docs: &Origin) -> Result<(), Refused> {
    crate::linked::say_from(&super::folder(data), at, docs).map_err(Refused::from)
}

pub(super) fn unsay_from(data: &Path, at: &Path) {
    crate::linked::unsay_from(&super::folder(data), at);
}

#[cfg(test)]
#[path = "kept_test.rs"]
mod tests;
