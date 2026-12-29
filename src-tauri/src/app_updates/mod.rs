//! Newer versions of Forgaya: looking for one, downloading it and installing it.
//!
//! Every file is checked with the public key in `tauri.conf.json` before it runs. Only the
//! owner has the other half of that key. See docs/ci.md.

use std::fmt::Display;
use std::path::PathBuf;
use std::time::Duration;

use tauri::async_runtime::Mutex;
use tauri::{AppHandle, Runtime};
use tauri_plugin_updater::{Error, Update, Updater, UpdaterExt};

use crate::messages::{Problem, UpdateMessage, UpdateProgressMessage};

/// How long the other side may be silent.
const ANSWER_WITHIN: Duration = Duration::from_secs(20);

/// What is different in a test. The real app has it all in `tauri.conf.json`.
#[derive(Default)]
pub struct UpdateParts {
    pub address: Option<String>,
    pub key: Option<String>,
    /// The program that is replaced.
    pub program: Option<PathBuf>,
}

pub struct AppUpdates {
    parts: UpdateParts,
    found: Mutex<Option<Found>>,
}

struct Found {
    update: Update,
    /// The installer, once it is downloaded and checked.
    installer: Option<Vec<u8>>,
}
impl AppUpdates {
    pub fn new(parts: UpdateParts) -> Self {
        Self {
            parts,
            found: Mutex::new(None),
        }
    }

    /// Asks whether there is a newer version. The answer is `None` when this is the newest.
    pub async fn look<R: Runtime>(
        &self,
        app: &AppHandle<R>,
    ) -> Result<Option<UpdateMessage>, Problem> {
        let update = self.updater(app)?.check().await.map_err(asking_failed)?;

        let mut found = self.found.lock().await;
        let Some(update) = update else {
            *found = None;
            return Ok(None);
        };
        let version = update.version.clone();
        // What is downloaded already is good for the same version.
        let installer = found
            .take()
            .filter(|before| before.update.signature == update.signature)
            .and_then(|before| before.installer);
        *found = Some(Found { update, installer });
        Ok(Some(UpdateMessage { version }))
    }

    /// Downloads the version that was found, if it is not here yet, and checks it.
    pub async fn get(
        &self,
        on_step: &(dyn Fn(UpdateProgressMessage) + Sync),
    ) -> Result<(), Problem> {
        let mut found = self.found.lock().await;
        let found = found.as_mut().ok_or(Problem::NoUpdate)?;
        if found.installer.is_some() {
            return Ok(());
        }
        let mut done = 0;
        let on_part = |size: usize, total| {
            done += size as u64;
            on_step(UpdateProgressMessage { done, total });
        };
        let installer = found.update.download(on_part, || {}).await;
        found.installer = Some(installer.map_err(getting_failed)?);
        Ok(())
    }

    /// Starts the installer, and Windows ends the app with that. So everything has to be
    /// saved before. The installer opens the new version.
    pub fn install(&self) -> Result<(), Problem> {
        let found = self.found.try_lock().ok();
        let found = found.as_ref().and_then(|found| found.as_ref());
        let Some((update, installer)) =
            found.and_then(|it| Some((&it.update, it.installer.as_ref()?)))
        else {
            return Err(Problem::NoUpdate);
        };
        update.install(installer).map_err(getting_failed)
    }

    fn updater<R: Runtime>(&self, app: &AppHandle<R>) -> Result<Updater, Problem> {
        let mut builder = app.updater_builder().configure_client(|client| {
            // There is no limit for all of it, because a download can take long.
            client
                .connect_timeout(ANSWER_WITHIN)
                .read_timeout(ANSWER_WITHIN)
        });
        if let Some(address) = &self.parts.address {
            let address = address.parse().map_err(|error| strange(&error))?;
            builder = builder
                .endpoints(vec![address])
                .map_err(|error| strange(&error))?;
        }
        if let Some(program) = &self.parts.program {
            builder = builder.executable_path(program);
        }
        let key = self.parts.key.clone().unwrap_or_else(|| saved_key(app));
        if key.is_empty() {
            return Err(Problem::UpdatesOff);
        }
        builder.pubkey(key).build().map_err(|error| strange(&error))
    }
}

/// The public key in `tauri.conf.json`.
fn saved_key<R: Runtime>(app: &AppHandle<R>) -> String {
    let settings = app.config().plugins.0.get("updater");
    let key = settings.and_then(|settings| settings["pubkey"].as_str());
    key.unwrap_or_default().to_owned()
}

fn asking_failed(error: Error) -> Problem {
    match error {
        Error::ReleaseNotFound => Problem::UpdatesMissing,
        Error::Reqwest(error) if !error.is_decode() => Problem::UpdatesUnreachable,
        error => strange(&error),
    }
}

fn getting_failed(error: Error) -> Problem {
    match error {
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => Problem::UpdateNotSigned,
        Error::Reqwest(_) | Error::Network(_) => Problem::UpdatesUnreachable,
        error => Problem::UpdateFailed {
            details: error.to_string(),
        },
    }
}

fn strange(error: &dyn Display) -> Problem {
    Problem::UpdatesStrange {
        details: error.to_string(),
    }
}

#[cfg(test)]
mod tests;
