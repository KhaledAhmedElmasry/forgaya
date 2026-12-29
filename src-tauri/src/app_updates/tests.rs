use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde_json::{Value, json};
use tauri::async_runtime::block_on;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tempfile::TempDir;

use super::*;

/// These stand in for a release: a file, its signature for version 99.0.0, and the public
/// half of a key whose other half was thrown away.
const INSTALLER: &[u8] = include_bytes!("../../../tests/setup/update/installer");
const SIGNATURE: &str = include_str!("../../../tests/setup/update/signature");
const PUBLIC_KEY: &str = include_str!("../../../tests/setup/update/public-key");

/// The public half of another one.
const OTHER_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEE4QTY0NkFENjg3MzVGQUQKUldTdFgzTm9yVWFtcURuaWVabkp4QndVZWN5VnEyWmtad1NLNlFydUdtekl5Qmc4MDEweUxlQnAK";

/// A web server on this computer that stands in for the releases on GitHub.
struct Releases {
    address: String,
    news: Arc<Mutex<Option<Value>>>,
    installer: Arc<Mutex<Vec<u8>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Releases {
    fn start() -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let releases = Self {
            address: format!("http://{}", listener.local_addr().unwrap()),
            news: Arc::default(),
            installer: Arc::new(Mutex::new(INSTALLER.to_vec())),
            asked: Arc::default(),
        };
        let news = Arc::clone(&releases.news);
        let installer = Arc::clone(&releases.installer);
        let asked = Arc::clone(&releases.asked);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(&stream).lines().map_while(Result::ok);
                let path = lines.next().unwrap().split(' ').nth(1).unwrap().to_owned();
                for _ in lines.take_while(|line| !line.is_empty()) {}
                let body = match path.as_str() {
                    "/latest.json" => locked(&news).as_ref().map(|it| it.to_string().into_bytes()),
                    "/installer" => Some(locked(&installer).clone()),
                    _ => None,
                };
                locked(&asked).push(path);
                let status = if body.is_some() {
                    "200 OK"
                } else {
                    "404 Not Found"
                };
                let body = body.unwrap_or_default();
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                // The app may have gone away meanwhile.
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        releases
    }

    fn announce(&self, version: &str, signature: &str) {
        let file = json!({ "signature": signature, "url": format!("{}/installer", self.address) });
        *locked(&self.news) = Some(json!({
            "version": version,
            "platforms": { "windows-x86_64": file, "linux-x86_64": file },
        }));
    }

    fn times_asked(&self, path: &str) -> usize {
        locked(&self.asked).iter().filter(|it| *it == path).count()
    }
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An installed app, with the settings of the real one but for the address and the key.
struct Installed {
    app: tauri::App<MockRuntime>,
    updates: AppUpdates,
    program: PathBuf,
    _folder: TempDir,
}

impl Installed {
    fn with(releases: &Releases) -> Self {
        Self::with_key(releases, PUBLIC_KEY)
    }

    fn with_key(releases: &Releases, key: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("forgaya");
        fs::write(&program, "the old version").unwrap();

        let settings: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        let mut context = mock_context(noop_assets());
        context
            .config_mut()
            .plugins
            .0
            .insert("updater".to_owned(), settings["plugins"]["updater"].clone());
        let app = mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap();
        let updates = AppUpdates::new(UpdateParts {
            address: Some(format!("{}/latest.json", releases.address)),
            key: Some(key.to_owned()),
            program: Some(program.clone()),
        });
        Self {
            app,
            updates,
            program,
            _folder: folder,
        }
    }

    fn look(&self) -> Result<Option<String>, Problem> {
        let found = block_on(self.updates.look(self.app.handle()))?;
        Ok(found.map(|update| update.version))
    }

    fn get(&self) -> Result<Vec<UpdateProgressMessage>, Problem> {
        let steps: Mutex<Vec<_>> = Mutex::default();
        block_on(self.updates.get(&|step| locked(&steps).push(step)))?;
        Ok(steps.into_inner().unwrap())
    }
}

#[test]
fn a_newer_version_is_found() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);

    assert_eq!(
        Installed::with(&releases).look(),
        Ok(Some("99.0.0".to_owned()))
    );
}

#[test]
fn the_same_version_and_an_older_one_are_no_update() {
    let releases = Releases::start();
    let installed = Installed::with(&releases);
    let current = installed.app.package_info().version.to_string();

    for version in [current.as_str(), "0.0.1"] {
        releases.announce(version, SIGNATURE);
        assert_eq!(installed.look(), Ok(None), "{version}");
    }
}

#[test]
fn an_update_is_downloaded_with_its_progress_and_installed() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);
    let installed = Installed::with(&releases);
    installed.look().unwrap();

    let steps = installed.get().unwrap();
    let size = INSTALLER.len() as u64;
    assert_eq!(
        steps.last(),
        Some(&UpdateProgressMessage {
            done: size,
            total: Some(size)
        })
    );
    assert_eq!(fs::read(&installed.program).unwrap(), b"the old version");

    // On Windows the installer would start here, and the test would end with the app.
    #[cfg(not(windows))]
    {
        installed.updates.install().unwrap();
        assert_eq!(fs::read(&installed.program).unwrap(), INSTALLER);
    }
}

// The viewer may have to close VLC first, and should not wait for the download again.
#[test]
fn an_update_is_downloaded_once() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);
    let installed = Installed::with(&releases);
    installed.look().unwrap();

    installed.get().unwrap();
    installed.look().unwrap();
    installed.get().unwrap();

    assert_eq!(releases.times_asked("/installer"), 1);
}

#[test]
fn a_file_that_was_changed_on_the_way_is_refused() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);
    locked(&releases.installer).push(b'!');
    let installed = Installed::with(&releases);
    installed.look().unwrap();

    assert_eq!(installed.get(), Err(Problem::UpdateNotSigned));
    assert_eq!(installed.updates.install(), Err(Problem::NoUpdate));
    assert_eq!(fs::read(&installed.program).unwrap(), b"the old version");
}

// Otherwise someone could give out an old version with a known fault as a new one.
#[test]
fn a_file_that_was_signed_as_another_version_is_refused() {
    let releases = Releases::start();
    releases.announce("99.0.1", SIGNATURE);
    let installed = Installed::with(&releases);
    installed.look().unwrap();

    assert_eq!(installed.get(), Err(Problem::UpdateNotSigned));
}

#[test]
fn a_file_that_another_key_signed_is_refused() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);
    let installed = Installed::with_key(&releases, OTHER_KEY);
    installed.look().unwrap();

    assert_eq!(installed.get(), Err(Problem::UpdateNotSigned));
}

#[test]
fn a_missing_answer_and_a_strange_one_are_told_apart() {
    let releases = Releases::start();
    let installed = Installed::with(&releases);
    assert_eq!(installed.look(), Err(Problem::UpdatesMissing));

    *locked(&releases.news) = Some(json!({ "hello": "there" }));
    assert!(matches!(
        installed.look(),
        Err(Problem::UpdatesStrange { .. })
    ));

    let nobody = Releases {
        address: "http://127.0.0.1:1".to_owned(),
        ..Releases::start()
    };
    assert_eq!(
        Installed::with(&nobody).look(),
        Err(Problem::UpdatesUnreachable)
    );
}

// Until the owner has made the key, nothing could be checked, so nothing is asked for.
#[test]
fn without_a_key_nobody_is_asked() {
    let releases = Releases::start();
    releases.announce("99.0.0", SIGNATURE);

    assert_eq!(
        Installed::with_key(&releases, "").look(),
        Err(Problem::UpdatesOff)
    );
    assert_eq!(releases.times_asked("/latest.json"), 0);
}

#[test]
fn nothing_can_be_downloaded_before_something_was_found() {
    let releases = Releases::start();
    let installed = Installed::with(&releases);

    assert_eq!(installed.get(), Err(Problem::NoUpdate));
    assert_eq!(installed.updates.install(), Err(Problem::NoUpdate));
}

#[test]
fn the_real_app_asks_only_its_own_releases_over_a_safe_line() {
    let settings: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let updater = &settings["plugins"]["updater"];

    assert_eq!(
        updater["endpoints"],
        json!([
            "https://github.com/KhaledAhmedElmasry/forgaya/releases/latest/download/latest.json"
        ])
    );
    assert_eq!(updater["requireSignedVersion"], json!(true));
    for danger in [
        "allowDowngrades",
        "dangerousInsecureTransportProtocol",
        "dangerousAcceptInvalidCerts",
        "dangerousAcceptInvalidHostnames",
    ] {
        assert!(updater[danger].is_null(), "{danger}");
    }
}
