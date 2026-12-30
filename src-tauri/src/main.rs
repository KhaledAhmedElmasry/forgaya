//! Starts the Forgaya window and answers its screens.

// Without this, Windows opens a black console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_account;
mod app_library;
mod app_updates;
mod browser;
mod commands;
#[cfg(debug_assertions)]
mod memory_vault;
mod messages;
mod only_one;

use std::path::PathBuf;
use std::thread;

use app_account::{AccountParts, AppAccount, Pace};
use app_library::{AppLibrary, AppParts, FindPlayer, posters_folder, saved_data};
use app_updates::{AppUpdates, UpdateParts};
use forgaya_core::Universes;
use forgaya_tmdb::Addresses;
use forgaya_trackit::ADDRESS as TRACKIT;
use forgaya_vault::SystemVault;
use forgaya_vlc::{VlcPlayer, find_vlc};
use only_one::Start;
use tauri::{App, AppHandle, Manager, Window, WindowEvent};

fn main() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && (window.state::<AppAccount>().asks_before_closing()
                    || hide_until_all_is_done(window))
            {
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::library,
            commands::episode_overviews,
            commands::pick_main_folder,
            commands::choose_folders,
            commands::check_library,
            commands::has_tmdb_key,
            commands::save_tmdb_key,
            commands::forget_tmdb_key,
            commands::open_tmdb_key_page,
            commands::match_titles,
            commands::search_titles,
            commands::pick_title,
            commands::keep_name,
            commands::play_video,
            commands::set_watched,
            commands::put_away,
            commands::follow_account,
            commands::sign_in,
            commands::stop_signing_in,
            commands::new_codes,
            commands::codes_are_saved,
            commands::close_without_codes,
            commands::answer_joining,
            commands::sign_out,
            commands::sync_now,
            commands::open_trackit,
            commands::look_for_update,
            commands::install_update,
        ])
        .build(tauri::generate_context!())?;

    let (parts, account) = match test_parts() {
        Some(parts) => parts,
        None => real_parts(&app)?,
    };
    // The window opens only when the app runs, so a second Forgaya never shows one.
    let Start::Go(only_one) = only_one::start(&parts.data) else {
        return Ok(());
    };
    // The window can show these pictures, and no other file.
    app.asset_protocol_scope()
        .allow_directory(posters_folder(&parts.data), false)?;
    app.manage(AppLibrary::new(parts));
    let account = AppAccount::new(account);
    account.start();
    app.manage(account);
    app.manage(AppUpdates::new(update_parts()));
    sort_early(app.handle().clone());
    if let Some(only_one) = only_one {
        let app = app.handle().clone();
        only_one.when_opened_again(move || show_window(&app));
    }

    app.run(|_, _| {});
    Ok(())
}

/// The window needs a while to open. The library is sorted meanwhile, so the screens get
/// it at once when they ask. If something is wrong with it, they hear it then.
fn sort_early(app: AppHandle) {
    thread::spawn(move || app.state::<AppLibrary>().saved());
}

/// While a video plays, closing the window only hides it, because the minutes still
/// have to be saved. The app ends with the video, once that is synced too. The answer is
/// `false` when the window can close now.
fn hide_until_all_is_done(window: &Window) -> bool {
    let leave = || {
        let app = window.app_handle().clone();
        move || {
            app.state::<AppAccount>().finish();
            app.exit(0);
        }
    };
    if window.state::<AppLibrary>().leave_after_video(leave()) {
        return window.hide().is_ok();
    }

    // Most of the time nothing is left to sync. If something is, waiting for it here would
    // keep the window from going away.
    let is_hidden = window.state::<AppAccount>().is_busy() && window.hide().is_ok();
    if is_hidden {
        thread::spawn(leave());
    }
    is_hidden
}

/// The answer is `false` when there is no window any more.
fn show_window(app: &AppHandle) -> bool {
    let Some(window) = app.get_webview_window("main") else {
        return false;
    };
    // It is enough that the window shows. Not every system lets it come to the front.
    app.state::<AppLibrary>().stay() && window.show().is_ok() && {
        let _ = window.unminimize();
        let _ = window.set_focus();
        true
    }
}

fn real_parts(app: &App) -> tauri::Result<(AppParts, AccountParts)> {
    let data = app.path().app_local_data_dir()?;
    let account = AccountParts {
        saved_in: saved_data(&data),
        vault: Box::new(SystemVault::new("Forgaya", "TrackIt sign-in")),
        address: TRACKIT.to_owned(),
        pace: Pace::default(),
    };
    let library = AppParts {
        data,
        vault: Box::new(SystemVault::new("Forgaya", "TMDB key")),
        tmdb: Addresses::default(),
        // It is looked for each time, so it can be installed while Forgaya is open.
        find_player: vlc_at(find_vlc),
        universes: Universes::real().clone(),
    };
    Ok((library, account))
}

fn vlc_at(find: impl Fn() -> Option<PathBuf> + Send + Sync + 'static) -> FindPlayer {
    Box::new(move || Some(Box::new(VlcPlayer::new(find()?))))
}

/// The tests of the window keep their data in a folder of their own, their passwords in
/// memory, know only story worlds that are made up, and ask their own small servers instead of TMDB and TrackIt. In place of VLC they can name
/// another program, and without one there is no VLC. So they never touch a real library,
/// a real key or a real account. An installed app does not have this.
#[cfg(debug_assertions)]
fn test_parts() -> Option<(AppParts, AccountParts)> {
    let data = PathBuf::from(std::env::var_os("FORGAYA_TEST_DATA")?);
    let vlc = std::env::var_os("FORGAYA_TEST_VLC").map(PathBuf::from);
    let tmdb = std::env::var("FORGAYA_TEST_TMDB").unwrap_or("http://127.0.0.1:1".to_owned());
    let account = AccountParts {
        saved_in: saved_data(&data),
        vault: Box::<memory_vault::MemoryVault>::default(),
        address: std::env::var("FORGAYA_TEST_TRACKIT").unwrap_or("http://127.0.0.1:1".to_owned()),
        pace: Pace::default(),
    };
    let library = AppParts {
        data,
        vault: Box::<memory_vault::MemoryVault>::default(),
        tmdb: Addresses {
            answers: format!("{tmdb}/3"),
            pictures: format!("{tmdb}/t/p"),
        },
        find_player: vlc_at(move || vlc.clone().filter(|vlc| vlc.is_file())),
        universes: Universes::from_list(
            &std::env::var("FORGAYA_TEST_UNIVERSES").unwrap_or_default(),
        ),
    };
    Some((library, account))
}

#[cfg(not(debug_assertions))]
fn test_parts() -> Option<(AppParts, AccountParts)> {
    None
}

/// In a test of the window, a small server stands in for the releases on GitHub, and a file
/// for the program. Without these, no test asks for an update.
#[cfg(debug_assertions)]
fn update_parts() -> UpdateParts {
    if std::env::var_os("FORGAYA_TEST_DATA").is_none() {
        return UpdateParts::default();
    }
    UpdateParts {
        address: std::env::var("FORGAYA_TEST_UPDATES").ok(),
        key: Some(std::env::var("FORGAYA_TEST_UPDATE_KEY").unwrap_or_default()),
        program: std::env::var_os("FORGAYA_TEST_PROGRAM").map(PathBuf::from),
    }
}

#[cfg(not(debug_assertions))]
fn update_parts() -> UpdateParts {
    UpdateParts::default()
}
