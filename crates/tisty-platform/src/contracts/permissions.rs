use std::fs::File;
use std::io;
use std::path::Path;

/// That a file or folder is the person's alone. It decides nothing about what is secret.
pub trait Permissions {
    fn ours_alone(&self, at: &Path) -> io::Result<()>;
    fn key_alone(&self, at: &Path) -> io::Result<()>;
    fn tucked(&self, home: &Path) -> io::Result<()>;
    /// Makes the file or fails with `AlreadyExists`: it never opens one that was there.
    fn made_private(&self, at: &Path) -> io::Result<File>;
}
