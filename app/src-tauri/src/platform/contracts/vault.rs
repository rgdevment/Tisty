use std::path::PathBuf;
use std::sync::Arc;

use tisty_carrier::{Hitch, Secrets};

use crate::reaching::Shelf;

/// Where the app keeps its secrets.
pub trait Vault {
    #[allow(
        dead_code,
        reason = "tests keep tokens in memory, so only a real run opens the vault"
    )]
    fn secrets(&self, shelf: Shelf, scope: &str) -> Result<Arc<dyn Secrets>, Hitch>;
    /// Where to note which secrets there are, when each install seals its own and they share the person's folder.
    #[allow(
        dead_code,
        reason = "only plugins note theirs, and tests note them in a folder of their own"
    )]
    fn noted(&self) -> Option<PathBuf> {
        None
    }
    /// What leaving Tisty empties, and only that.
    fn emptied(&self);
}
