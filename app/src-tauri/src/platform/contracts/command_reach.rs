use std::io;
use std::path::{Path, PathBuf};

/// That other programs find `tisty`. Deciding to go into the path or out of it stays common.
pub trait CommandReach {
    /// The name the command goes by in its folder.
    const CLI: &'static str;

    fn keep(&self, paths: tisty_core::Paths);
    /// Takes away only what belongs to this installation.
    fn out_of_reach(&self) -> io::Result<bool>;
    fn aliased(&self) -> Option<PathBuf>;
    fn settled(&self, at: &Path) -> PathBuf;
    fn resource(&self, exe: &Path, name: &str) -> PathBuf;
}
