//! macOS keeps a person's tokens in its own keychain.

use std::sync::Arc;

use keyring_core::CredentialStore;

pub(crate) fn native_store() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(apple_native_keyring_store::keychain::Store::new()?)
}

/// What the carrier hands out on macOS.
pub mod exports {
    pub use crate::platform::unix::keychain::Keychain;
}
