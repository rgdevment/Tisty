use std::path::{Path, PathBuf};

/// Reading HEIC and making photos smaller. The cache and its sweeping stay common.
pub trait Pictures {
    fn reads_heic(&self) -> bool;
    fn as_seen(&self, found: PathBuf, cache: &Path) -> Option<PathBuf>;
    /// Blocks. Leaves the whole file or none, and the photo upright.
    fn written(&self, from: &Path, into: &Path, quality: f32, longest: Option<u32>) -> bool;
}
