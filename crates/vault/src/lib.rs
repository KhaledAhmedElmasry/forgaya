//! The password store of the system: Windows Credential Manager on Windows.
//!
//! What is in it can be read by programs of the same Windows user, and by nobody
//! else. It is never in a file of Forgaya.

use forgaya_actions::{KeyVault, VaultError};
use keyring::{Entry, Error};

/// One password of Forgaya in the store of the system.
#[derive(Debug, Clone)]
pub struct SystemVault {
    app: String,
    name: &'static str,
}

impl SystemVault {
    /// `app` is the name that Windows shows beside the password.
    #[must_use]
    pub fn new(app: &str) -> Self {
        Self {
            app: app.to_owned(),
            name: "TMDB key",
        }
    }

    fn entry(&self) -> Result<Entry, Error> {
        Entry::new(&self.app, self.name)
    }
}

impl KeyVault for SystemVault {
    fn key(&self) -> Result<Option<String>, VaultError> {
        match self.entry().and_then(|entry| entry.get_password()) {
            Ok(key) => Ok(Some(key)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failure(error)),
        }
    }

    fn save_key(&self, key: &str) -> Result<(), VaultError> {
        self.entry()
            .and_then(|entry| entry.set_password(key))
            .map_err(failure)
    }

    fn forget_key(&self) -> Result<(), VaultError> {
        match self.entry().and_then(|entry| entry.delete_credential()) {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failure(error)),
        }
    }
}

fn failure(error: Error) -> VaultError {
    VaultError(Box::new(error))
}
