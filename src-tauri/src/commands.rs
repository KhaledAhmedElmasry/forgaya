//! What the screens may ask. Every command here is also listed in `build.rs` and
//! allowed in `capabilities/main.json`.
//!
//! `async` keeps the window alive while the disk is read.

// Tauri hands every argument over by value.
#![allow(clippy::needless_pass_by_value)]

use tauri::ipc::Channel;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::app_account::AppAccount;
use crate::app_library::AppLibrary;
use crate::app_updates::AppUpdates;
use crate::browser;
use crate::messages::{
    AccountEventMessage, AccountMessage, CheckMessage, FoldersMessage, HitMessage, KeyMessage,
    LibraryMessage, MatchProgressMessage, NewsMessage, OverviewMessage, PickedFolderMessage,
    PlayEventMessage, PlayRequestMessage, Problem, TitleKindMessage, UpdateMessage,
    UpdateProgressMessage, VideoKeyMessage, WhichMessage,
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
    browser::open(KEY_PAGE)
}

#[tauri::command(async)]
pub fn match_titles(
    library: State<'_, AppLibrary>,
    account: State<'_, AppAccount>,
    progress: Channel<MatchProgressMessage>,
) -> Result<MatchProgressMessage, Problem> {
    let end = library.match_titles(&|step| {
        // It fails only when the window is gone, and then nobody is waiting.
        let _ = progress.send(step);
    });
    // Only a title with a match can be synced.
    account.changed();
    end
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
    account: State<'_, AppAccount>,
    title: KeyMessage,
    id: u32,
) -> Result<(), Problem> {
    library.pick(&title, id)?;
    account.changed();
    Ok(())
}

#[tauri::command(async)]
pub fn keep_name(
    library: State<'_, AppLibrary>,
    account: State<'_, AppAccount>,
    title: KeyMessage,
) -> Result<(), Problem> {
    library.keep_name(&title)?;
    // What went to the wrong title has to go from there.
    account.changed();
    Ok(())
}

/// Opens a video in VLC. It answers when VLC has started, and the events follow until
/// VLC is closed.
#[tauri::command(async)]
pub fn play_video(
    library: State<'_, AppLibrary>,
    account: State<'_, AppAccount>,
    request: PlayRequestMessage,
    events: Channel<PlayEventMessage>,
) -> Result<(), Problem> {
    let account = account.inner().clone();
    library.play(&request, move |event| {
        match event {
            PlayEventMessage::At { .. } | PlayEventMessage::NoLength => account.is_playing(),
            PlayEventMessage::Closed { .. } | PlayEventMessage::Failed { .. } => account.sync_now(),
        }
        // The window may be gone, and the minutes are saved all the same.
        let _ = events.send(event);
    })
}

/// Marks movies and episodes as watched or not, by hand.
#[tauri::command(async)]
pub fn set_watched(
    library: State<'_, AppLibrary>,
    account: State<'_, AppAccount>,
    videos: Vec<VideoKeyMessage>,
    watched: bool,
) -> Result<(), Problem> {
    library.set_watched(&videos, watched)?;
    account.changed();
    Ok(())
}

/// Takes a title out of Continue watching until it is played again.
#[tauri::command(async)]
pub fn put_away(library: State<'_, AppLibrary>, title: KeyMessage) -> Result<(), Problem> {
    library.put_away(&title)
}

/// Gives the account as it is now. The events follow for as long as the window is open.
#[tauri::command(async)]
pub fn follow_account(
    account: State<'_, AppAccount>,
    events: Channel<AccountEventMessage>,
) -> Result<AccountMessage, Problem> {
    account.follow(move |event| events.send(event.clone()).is_ok())
}

/// New episodes that TrackIt tells of. Every change comes as an event of the account.
#[tauri::command(async)]
pub fn news(account: State<'_, AppAccount>) -> Result<NewsMessage, Problem> {
    account.news()
}

#[tauri::command(async)]
pub fn mark_read(account: State<'_, AppAccount>, which: WhichMessage) -> Result<(), Problem> {
    account.mark_read(&which.into())
}

#[tauri::command(async)]
pub fn delete_notices(account: State<'_, AppAccount>, which: WhichMessage) -> Result<(), Problem> {
    account.delete_notices(&which.into())
}

/// Turns the switch of a series on or off, here and on TrackIt.
#[tauri::command(async)]
pub fn switch_series(
    account: State<'_, AppAccount>,
    series: u32,
    name: String,
    is_on: bool,
) -> Result<(), Problem> {
    account.switch(series, name, is_on)
}

#[tauri::command(async)]
pub fn show_on_desktop(account: State<'_, AppAccount>, shows: bool) -> Result<(), Problem> {
    account.show_on_desktop(shows)
}

/// Opens TrackIt in the viewer’s own browser to sign in there. The answer comes when they are
/// back, and is `false` when they gave up. The new state comes as an event.
#[tauri::command(async)]
pub fn sign_in(account: State<'_, AppAccount>, window: WebviewWindow) -> Result<bool, Problem> {
    let is_signed_in = account.sign_in(browser::open)?;
    if is_signed_in {
        // The browser lies over it now. If it stays there, the viewer finds it by itself.
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    Ok(is_signed_in)
}

/// The viewer does not want to sign in any more, so what the browser says does not count.
#[tauri::command]
pub fn stop_signing_in(account: State<'_, AppAccount>) {
    account.stop_signing_in();
}

/// Makes new recovery codes. The answer is these codes, and the old ones stop working.
#[tauri::command(async)]
pub fn new_codes(account: State<'_, AppAccount>, password: String) -> Result<Vec<String>, Problem> {
    account.new_codes(&password)
}

/// The viewer has saved the recovery codes, so closing does not ask about them any more.
#[tauri::command]
pub fn codes_are_saved(account: State<'_, AppAccount>) {
    account.codes_are_saved();
}

/// Closes the window, also when recovery codes are not saved.
#[tauri::command]
pub fn close_without_codes(account: State<'_, AppAccount>, app: AppHandle) {
    account.codes_are_saved();
    crate::quit(&app);
}

/// Whether what was watched here so far goes to the account that is new here.
#[tauri::command(async)]
pub fn answer_joining(account: State<'_, AppAccount>, add: bool) -> Result<(), Problem> {
    account.answer_joining(add)
}

#[tauri::command(async)]
pub fn sign_out(account: State<'_, AppAccount>) -> Result<(), Problem> {
    account.sign_out()
}

#[tauri::command(async)]
pub fn sync_now(account: State<'_, AppAccount>) {
    account.sync_now();
}

/// Opens TrackIt in the viewer's own browser. The answer is whether that worked.
#[tauri::command(async)]
pub fn open_trackit(account: State<'_, AppAccount>) -> bool {
    browser::open(account.website())
}

/// Asks whether there is a newer Forgaya. The answer is `None` when this is the newest.
#[tauri::command]
pub async fn look_for_update(
    app: AppHandle,
    updates: State<'_, AppUpdates>,
) -> Result<Option<UpdateMessage>, Problem> {
    updates.look(&app).await
}

/// Downloads the newer Forgaya and starts its installer, and with that this one ends. So
/// there is an answer only if something is in the way.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    updates: State<'_, AppUpdates>,
    library: State<'_, AppLibrary>,
    account: State<'_, AppAccount>,
    progress: Channel<UpdateProgressMessage>,
) -> Result<(), Problem> {
    let may_end = || match () {
        () if library.is_playing() => Err(Problem::VideoIsPlaying),
        () if account.has_new_codes() => Err(Problem::CodesNotSaved),
        () => Ok(()),
    };
    // It is better to know this before the download, and it can change meanwhile.
    may_end()?;
    updates
        .get(&|step| {
            let _ = progress.send(step);
        })
        .await?;
    let syncing = account.inner().clone();
    // If it breaks off, the next start of the app syncs the rest.
    let _ = tauri::async_runtime::spawn_blocking(move || syncing.finish()).await;
    may_end()?;
    updates.install()?;
    // Windows has ended it by now.
    app.exit(0);
    Ok(())
}
