use std::path::{Path, PathBuf};

/// Where each cloud leaves its folder. It reads names and attributes only, and talks to no cloud.
pub trait CloudFolders {
    fn ordered(&self) -> Vec<(&'static str, &'static str)>;
    /// `None` is "that cloud is not installed".
    fn found(&self, key: &str, home: &Path) -> Option<PathBuf>;
    fn away(&self, at: &Path) -> bool;
}
