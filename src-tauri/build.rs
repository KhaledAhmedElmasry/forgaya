/// The commands of this app. Without this list, every page could call them all.
/// Each one also needs its `allow-` line in capabilities/main.json.
const COMMANDS: &[&str] = &[
    "library",
    "episode_overviews",
    "pick_main_folder",
    "choose_folders",
    "check_library",
    "has_tmdb_key",
    "save_tmdb_key",
    "forget_tmdb_key",
    "open_tmdb_key_page",
    "match_titles",
    "search_titles",
    "pick_title",
    "keep_name",
    "play_video",
    "set_watched",
    "put_away",
    "follow_account",
    "sign_in",
    "stop_signing_in",
    "new_codes",
    "codes_are_saved",
    "close_without_codes",
    "answer_joining",
    "sign_out",
    "sync_now",
    "open_trackit",
    "news",
    "mark_read",
    "delete_notices",
    "switch_series",
    "show_on_desktop",
    "look_for_update",
    "install_update",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("the app settings are valid");
}
