use std::sync::Arc;

use tisty_carrier::{Hitch, Secrets};

use crate::platform::{Current, Vault};
use crate::reaching::Shelf;

impl Vault for Current {
    fn secrets(&self, _shelf: Shelf, scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
        Ok(Arc::new(tisty_carrier::Keychain::native(scope)?))
    }

    fn emptied(&self) {}
}
