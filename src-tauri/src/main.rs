//! Starts the Forgaya window and answers its screens.

// Without this, Windows opens a black console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_library;
mod commands;
mod messages;

use std::path::PathBuf;

use app_library::AppLibrary;
use tauri::Manager;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data = match test_data_folder() {
                Some(folder) => folder,
                None => app.path().app_local_data_dir()?,
            };
            app.manage(AppLibrary::new(data.join("forgaya.db")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::library,
            commands::pick_main_folder,
            commands::choose_folders,
            commands::check_library,
        ])
        .run(tauri::generate_context!())
}

/// Where the tests of the window keep their data, so they never touch a real
/// library. An installed app does not look for it.
fn test_data_folder() -> Option<PathBuf> {
    cfg!(debug_assertions)
        .then(|| std::env::var_os("FORGAYA_TEST_DATA"))
        .flatten()
        .map(PathBuf::from)
}
