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
    /// What leaving Tisty empties, and only that.
    fn emptied(&self);
}
