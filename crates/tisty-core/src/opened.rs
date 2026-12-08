use std::path::Path;
use std::time::Duration;

use crate::State;
use crate::cache::Read;
use crate::event::SCHEMA_VERSION;
use crate::witness::{self, Fact, channel};

/// Measured in release: 100 000 events replay in about 0.5 s.
pub const SLOW_REPLAY: Duration = Duration::from_millis(1_500);

/// One significant figure, so lines that differ only by noise still fold together.
pub fn coarse(took: Duration) -> usize {
    let ms = took.as_millis().min(usize::MAX as u128) as usize;
    let step = 10usize.pow(ms.max(10).ilog10());
    ms / step * step
}

pub fn told(store_root: &Path, cache_dir: &Path, state: &State, read: Read, took: Duration) {
    let attachments: u64 = state.kept.values().map(|(_, bytes)| *bytes).sum();
    witness::note(
        channel::STORE,
        "the store was read",
        &[
            ("schema", Fact::Count(SCHEMA_VERSION as usize)),
            ("cache", Fact::Code(read.code())),
            ("tasks", Fact::Count(state.tasks.len())),
            ("lists", Fact::Count(state.lists.len())),
            ("docs", Fact::Count(state.docs.len())),
            ("attachments", Fact::Count(state.kept.len())),
            ("attachment_bytes", Fact::Bytes(attachments)),
            ("machines", Fact::Count(state.devices.len())),
            ("store_bytes", Fact::Bytes(history_weighs(store_root))),
            ("cache_bytes", Fact::Bytes(cache_weighs(cache_dir))),
            ("ms", Fact::Count(coarse(took))),
        ],
    );
}

pub(crate) fn replayed(read: Read, events: usize, took: Duration) {
    if took < SLOW_REPLAY {
        return;
    }
    witness::note(
        channel::STORE,
        "the whole history was read again, slowly",
        &[
            ("cache", Fact::Code(read.code())),
            ("events", Fact::Count(events)),
            ("ms", Fact::Count(coarse(took))),
        ],
    );
}

/// The door measured a 55 KB document read well under this in release.
pub const SLOW_DOCUMENT: Duration = Duration::from_millis(500);

pub fn slow_document(took: Duration, bytes: usize) {
    if took >= SLOW_DOCUMENT {
        witness::note(
            channel::WINDOW,
            "a document was slow to open",
            &[
                ("bytes", Fact::Bytes(bytes as u64)),
                ("ms", Fact::Count(coarse(took))),
            ],
        );
    }
}

fn history_weighs(store_root: &Path) -> u64 {
    let Ok(devices) = std::fs::read_dir(store_root) else {
        return 0;
    };
    devices
        .filter_map(|one| one.ok())
        .filter_map(|device| std::fs::read_dir(device.path()).ok())
        .flatten()
        .filter_map(|one| one.ok())
        .filter(|one| one.path().extension().is_some_and(|ext| ext == "tisty"))
        .filter_map(|one| one.metadata().ok())
        .map(|meta| meta.len())
        .sum()
}

fn cache_weighs(cache_dir: &Path) -> u64 {
    ["read.db", "read.db-wal"]
        .iter()
        .filter_map(|name| std::fs::metadata(cache_dir.join(name)).ok())
        .map(|meta| meta.len())
        .sum()
}

#[cfg(test)]
#[path = "opened_test.rs"]
mod tests;
