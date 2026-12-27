use std::sync::{Mutex, PoisonError};

use forgaya_actions::{KeyVault, VaultError};

/// Keeps the key only while the app runs. It is for tests, so they never touch
/// the password store of the person who runs them.
#[derive(Default)]
pub struct MemoryVault(Mutex<Option<String>>);

impl MemoryVault {
    fn set(&self, key: Option<String>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = key;
    }
}

impl KeyVault for MemoryVault {
    fn key(&self) -> Result<Option<String>, VaultError> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }

    fn save_key(&self, key: &str) -> Result<(), VaultError> {
        self.set(Some(key.to_owned()));
        Ok(())
    }

    fn forget_key(&self) -> Result<(), VaultError> {
        self.set(None);
        Ok(())
    }
}
