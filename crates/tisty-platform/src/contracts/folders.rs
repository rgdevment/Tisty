use std::path::{Path, PathBuf};

/// Where the store, its settings and its cache live when nothing says otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    pub data: PathBuf,
    pub config: PathBuf,
    pub cache: PathBuf,
}

/// Where Tisty keeps its things by default. Absolute paths, and the same from one version to the next.
pub trait Folders {
    fn home(&self) -> Option<PathBuf>;
    fn defaults(&self) -> Option<Roots>;
    fn shared_home(&self) -> Option<PathBuf>;
    /// The folder Tisty used before, which moving the store still has to find.
    fn legacy_home(&self) -> Option<PathBuf>;
    fn store_home(&self, local: &Path) -> Option<PathBuf>;
    #[allow(clippy::wrong_self_convention)]
    fn from_the_store(&self, running: &Path) -> bool;
}
