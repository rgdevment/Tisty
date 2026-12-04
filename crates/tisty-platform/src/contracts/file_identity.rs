use std::fs::Metadata;
use std::hash::Hash;
use std::io;
use std::path::Path;

/// Whether two paths are one file. It compares no content and sees no change.
pub trait FileIdentity {
    type Twin: Eq + Hash;
    /// `volume:index` in hexadecimal, kept in front of a path and read back, so its form never changes.
    fn told_apart(&self, at: &Path) -> Option<String>;
    fn twin(&self, told: &Metadata, at: &Path) -> io::Result<Self::Twin>;
}

/// The one form `told_apart` writes, or nothing when the system gives no index.
pub(crate) fn mark(volume: u64, index: u64) -> Option<String> {
    (index != 0).then(|| format!("{volume:x}:{index:x}"))
}

#[cfg(test)]
#[path = "file_identity_test.rs"]
mod tests;
