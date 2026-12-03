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
