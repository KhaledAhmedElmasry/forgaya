//! Starts the Forgaya window and answers its screens.

// Without this, Windows opens a black console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_library;
mod commands;
#[cfg(debug_assertions)]
mod memory_vault;
mod messages;

use std::path::PathBuf;

use app_library::{AppLibrary, AppParts, posters_folder};
use forgaya_tmdb::Addresses;
use forgaya_vault::SystemVault;
use tauri::{App, Manager};

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let parts = match test_parts() {
                Some(parts) => parts,
                None => real_parts(app)?,
            };
            // The window can show these pictures, and no other file.
            app.asset_protocol_scope()
                .allow_directory(posters_folder(&parts.data), false)?;
            app.manage(AppLibrary::new(parts));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::library,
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
        ])
        .run(tauri::generate_context!())
}

fn real_parts(app: &App) -> tauri::Result<AppParts> {
    Ok(AppParts {
        data: app.path().app_local_data_dir()?,
        vault: Box::new(SystemVault::new("Forgaya")),
        tmdb: Addresses::default(),
    })
}

/// The tests of the window keep their data in a folder of their own, their key in
/// memory, and ask their own small server instead of TMDB. So they never touch a
/// real library or a real key. An installed app does not have this.
#[cfg(debug_assertions)]
fn test_parts() -> Option<AppParts> {
    let data = PathBuf::from(std::env::var_os("FORGAYA_TEST_DATA")?);
    let tmdb = std::env::var("FORGAYA_TEST_TMDB").unwrap_or("http://127.0.0.1:1".to_owned());
    Some(AppParts {
        data,
        vault: Box::<memory_vault::MemoryVault>::default(),
        tmdb: Addresses {
            answers: format!("{tmdb}/3"),
            pictures: format!("{tmdb}/t/p"),
        },
    })
}

#[cfg(not(debug_assertions))]
fn test_parts() -> Option<AppParts> {
    None
}
