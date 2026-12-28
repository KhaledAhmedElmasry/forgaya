use std::sync::{Mutex, MutexGuard, PoisonError};

use forgaya_actions::{KeyVault, VaultError};
use keyring_core::api::CredentialStoreApi;
use keyring_core::{Entry, Error};
use windows_native_keyring_store::Store;

/// One password of Forgaya in Windows Credential Manager.
pub struct SystemVault {
    app: String,
    name: String,
    /// What was read or written last. Windows may answer a question from another
    /// thread as it was before a change, so a change is never read back.
    last: Mutex<Option<Last>>,
}

/// The password, or that there is none.
type Last = Option<String>;

impl SystemVault {
    /// Windows shows both names beside the password. `name` tells the passwords of one app
    /// apart.
    #[must_use]
    pub fn new(app: &str, name: &str) -> Self {
        Self {
            app: app.to_owned(),
            name: name.to_owned(),
            last: Mutex::default(),
        }
    }

    fn entry(&self) -> Result<Entry, Error> {
        Store::new()?.build(&self.app, &self.name, None)
    }

    fn last(&self) -> MutexGuard<'_, Option<Last>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl KeyVault for SystemVault {
    fn key(&self) -> Result<Option<String>, VaultError> {
        let mut last = self.last();
        if let Some(key) = &*last {
            return Ok(key.clone());
        }

        let key = match self.entry().and_then(|entry| entry.get_password()) {
            Ok(key) => Some(key),
            Err(Error::NoEntry) => None,
            Err(error) => return Err(failure(error)),
        };
        *last = Some(key.clone());
        Ok(key)
    }

    fn save_key(&self, key: &str) -> Result<(), VaultError> {
        let mut last = self.last();
        self.entry()
            .and_then(|entry| entry.set_password(key))
            .map_err(failure)?;
        *last = Some(Some(key.to_owned()));
        Ok(())
    }

    fn forget_key(&self) -> Result<(), VaultError> {
        let mut last = self.last();
        match self.entry().and_then(|entry| entry.delete_credential()) {
            Ok(()) | Err(Error::NoEntry) => {
                *last = Some(None);
                Ok(())
            }
            Err(error) => Err(failure(error)),
        }
    }
}

fn failure(error: Error) -> VaultError {
    VaultError(Box::new(error))
}
