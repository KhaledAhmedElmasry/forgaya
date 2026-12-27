/// The commands of this app. Without this list, every page could call them all.
/// Each one also needs its `allow-` line in capabilities/main.json.
const COMMANDS: &[&str] = &[
    "library",
    "pick_main_folder",
    "choose_folders",
    "check_library",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("the app settings are valid");
}
