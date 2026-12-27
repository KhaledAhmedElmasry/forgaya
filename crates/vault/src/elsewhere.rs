use std::io;

use forgaya_actions::{KeyVault, VaultError};

/// Forgaya is only for Windows yet. On other systems it says that there is no
/// store, and never keeps the key in a less safe place.
#[derive(Debug)]
pub struct SystemVault;

impl SystemVault {
    #[must_use]
    pub fn new(_app: &str) -> Self {
        Self
    }
}

impl KeyVault for SystemVault {
    fn key(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save_key(&self, _key: &str) -> Result<(), VaultError> {
        Err(VaultError(Box::new(io::Error::new(
            io::ErrorKind::Unsupported,
            "Forgaya keeps keys only on Windows yet",
        ))))
    }

    fn forget_key(&self) -> Result<(), VaultError> {
        Ok(())
    }
}
