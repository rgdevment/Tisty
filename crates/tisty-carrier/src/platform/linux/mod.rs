//! Linux keeps a person's tokens in the Secret Service, reached over D-Bus.

use std::sync::Arc;

use keyring_core::CredentialStore;

pub(crate) fn native_store() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(zbus_secret_service_keyring_store::Store::new()?)
}

/// What the carrier hands out on Linux.
pub mod exports {
    pub use crate::platform::unix::keychain::Keychain;
}
