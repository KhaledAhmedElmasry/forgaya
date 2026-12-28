//! Starts the Forgaya window and answers its screens.

// Without this, Windows opens a black console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_library;
mod commands;
#[cfg(debug_assertions)]
mod memory_vault;
mod messages;
mod only_one;

use std::path::PathBuf;
use std::thread;

use app_library::{AppLibrary, AppParts, FindPlayer, posters_folder};
use forgaya_tmdb::Addresses;
use forgaya_vault::SystemVault;
use forgaya_vlc::{VlcPlayer, find_vlc};
use only_one::Start;
use tauri::{App, AppHandle, Manager, Window, WindowEvent};

fn main() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && hide_until_the_video_ends(window)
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
        ])
        .build(tauri::generate_context!())?;

    let parts = match test_parts() {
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
/// have to be saved. The app ends with the video.
fn hide_until_the_video_ends(window: &Window) -> bool {
    let app = window.app_handle().clone();
    let library = window.state::<AppLibrary>();

    library.leave_after_video(move || app.exit(0)) && window.hide().is_ok()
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

fn real_parts(app: &App) -> tauri::Result<AppParts> {
    Ok(AppParts {
        data: app.path().app_local_data_dir()?,
        vault: Box::new(SystemVault::new("Forgaya")),
        tmdb: Addresses::default(),
        // It is looked for each time, so it can be installed while Forgaya is open.
        find_player: vlc_at(find_vlc),
    })
}

fn vlc_at(find: impl Fn() -> Option<PathBuf> + Send + Sync + 'static) -> FindPlayer {
    Box::new(move || Some(Box::new(VlcPlayer::new(find()?))))
}

/// The tests of the window keep their data in a folder of their own, their key in
/// memory, and ask their own small server instead of TMDB. In place of VLC they can name
/// another program, and without one there is no VLC. So they never touch a real library
/// or a real key. An installed app does not have this.
#[cfg(debug_assertions)]
fn test_parts() -> Option<AppParts> {
    let data = PathBuf::from(std::env::var_os("FORGAYA_TEST_DATA")?);
    let vlc = std::env::var_os("FORGAYA_TEST_VLC").map(PathBuf::from);
    let tmdb = std::env::var("FORGAYA_TEST_TMDB").unwrap_or("http://127.0.0.1:1".to_owned());
    Some(AppParts {
        data,
        vault: Box::<memory_vault::MemoryVault>::default(),
        tmdb: Addresses {
            answers: format!("{tmdb}/3"),
            pictures: format!("{tmdb}/t/p"),
        },
        find_player: vlc_at(move || vlc.clone().filter(|vlc| vlc.is_file())),
    })
}

#[cfg(not(debug_assertions))]
fn test_parts() -> Option<AppParts> {
    None
}
