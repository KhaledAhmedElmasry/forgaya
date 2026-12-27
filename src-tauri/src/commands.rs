//! What the screens may ask. Every command here is also listed in `build.rs` and
//! allowed in `capabilities/main.json`.
//!
//! `async` keeps the window alive while the disk is read.

// Tauri hands every argument over by value.
#![allow(clippy::needless_pass_by_value)]

use tauri::ipc::Channel;
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::app_library::AppLibrary;
use crate::messages::{
    CheckMessage, FoldersMessage, HitMessage, KeyMessage, LibraryMessage, MatchProgressMessage,
    OverviewMessage, PickedFolderMessage, PlayEventMessage, PlayRequestMessage, Problem,
    TitleKindMessage, VideoKeyMessage,
};

/// Where TMDB gives everyone their own key.
const KEY_PAGE: &str = "https://www.themoviedb.org/settings/api";

#[tauri::command(async)]
pub fn library(library: State<'_, AppLibrary>) -> Result<Option<LibraryMessage>, Problem> {
    library.saved()
}

/// What happens in the episodes of a series. The library leaves it out, because it would be
/// most of it, and only the page of that series shows it.
#[tauri::command(async)]
pub fn episode_overviews(
    library: State<'_, AppLibrary>,
    series: KeyMessage,
) -> Result<Vec<OverviewMessage>, Problem> {
    library.episode_overviews(&series)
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

/// Whether a key is saved. The key itself never goes to the screens.
#[tauri::command(async)]
pub fn has_tmdb_key(library: State<'_, AppLibrary>) -> Result<bool, Problem> {
    library.has_key()
}

#[tauri::command(async)]
pub fn save_tmdb_key(library: State<'_, AppLibrary>, key: String) -> Result<(), Problem> {
    library.save_key(&key)
}

#[tauri::command(async)]
pub fn forget_tmdb_key(library: State<'_, AppLibrary>) -> Result<(), Problem> {
    library.forget_key()
}

/// Opens the page of TMDB with the key in the viewer's own browser. The answer is
/// whether that worked.
#[tauri::command(async)]
pub fn open_tmdb_key_page() -> bool {
    open::that_detached(KEY_PAGE).is_ok()
}

#[tauri::command(async)]
pub fn match_titles(
    library: State<'_, AppLibrary>,
    progress: Channel<MatchProgressMessage>,
) -> Result<MatchProgressMessage, Problem> {
    library.match_titles(&|step| {
        // It fails only when the window is gone, and then nobody is waiting.
        let _ = progress.send(step);
    })
}

#[tauri::command(async)]
pub fn search_titles(
    library: State<'_, AppLibrary>,
    kind: TitleKindMessage,
    text: String,
) -> Result<Vec<HitMessage>, Problem> {
    library.search(kind, &text)
}

#[tauri::command(async)]
pub fn pick_title(
    library: State<'_, AppLibrary>,
    title: KeyMessage,
    id: u32,
) -> Result<(), Problem> {
    library.pick(&title, id)
}

#[tauri::command(async)]
pub fn keep_name(library: State<'_, AppLibrary>, title: KeyMessage) -> Result<(), Problem> {
    library.keep_name(&title)
}

/// Opens a video in VLC. It answers when VLC has started, and the events follow until
/// VLC is closed.
#[tauri::command(async)]
pub fn play_video(
    library: State<'_, AppLibrary>,
    request: PlayRequestMessage,
    events: Channel<PlayEventMessage>,
) -> Result<(), Problem> {
    library.play(&request, move |event| {
        // The window may be gone, and the minutes are saved all the same.
        let _ = events.send(event);
    })
}

/// Marks movies and episodes as watched or not, by hand.
#[tauri::command(async)]
pub fn set_watched(
    library: State<'_, AppLibrary>,
    videos: Vec<VideoKeyMessage>,
    watched: bool,
) -> Result<(), Problem> {
    library.set_watched(&videos, watched)
}
