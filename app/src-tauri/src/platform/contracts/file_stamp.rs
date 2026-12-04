use std::fs::Metadata;
use std::path::Path;

/// The mark that changes with every write.
pub trait FileStamp {
    /// Changes with every write and every rename, and never goes back when dates are set by hand.
    fn identity(&self, at: &Path, told: &Metadata) -> String;
}
