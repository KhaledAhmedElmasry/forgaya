//! What the screens may ask. Every command here is also listed in `build.rs` and
//! allowed in `capabilities/main.json`.
//!
//! `async` keeps the window alive while the disk is read.

// Tauri hands every argument over by value.
#![allow(clippy::needless_pass_by_value)]

use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::app_library::AppLibrary;
use crate::messages::{CheckMessage, FoldersMessage, LibraryMessage, PickedFolderMessage, Problem};

#[tauri::command(async)]
pub fn library(library: State<'_, AppLibrary>) -> Result<Option<LibraryMessage>, Problem> {
    library.saved()
}

/// Opens the folder window of the system. The answer is `None` if it was closed.
#[tauri::command(async)]
pub fn pick_main_folder(
    window: WebviewWindow,
    title: String,
) -> Result<Option<PickedFolderMessage>, Problem> {
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .blocking_pick_folder()
        .and_then(|folder| folder.into_path().ok())
        .map(|main| AppLibrary::look_in(&main))
        .transpose()
}

#[tauri::command(async)]
pub fn choose_folders(
    library: State<'_, AppLibrary>,
    folders: FoldersMessage,
) -> Result<(), Problem> {
    library.choose(&folders)
}

#[tauri::command(async)]
pub fn check_library(library: State<'_, AppLibrary>) -> Result<CheckMessage, Problem> {
    library.check()
}
