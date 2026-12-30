//! The small icon near the clock. Forgaya keeps running behind it after its window is closed,
//! so it hears of new episodes.

use tauri::App;

/// Puts the icon there. The answer is `false` when this system has no place for it. Then
/// closing the window ends the app, because nobody could open it again.
#[cfg(windows)]
pub fn add(app: &App) -> bool {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    use crate::words::words;

    let add = || -> tauri::Result<()> {
        let item = |id: &str| {
            let words = words(&format!("tray.{id}"), &[]);
            MenuItem::with_id(app, id, words, true, None::<&str>)
        };
        let mut icon = TrayIconBuilder::with_id("forgaya")
            .tooltip("Forgaya")
            .menu(&Menu::with_items(app, &[&item("open")?, &item("quit")?])?)
            // A press on it opens the window, and the other button of the mouse the menu.
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id().as_ref() {
                "open" => drop(crate::show_window(app)),
                "quit" => crate::quit(app),
                _ => {}
            })
            .on_tray_icon_event(|icon, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    crate::show_window(icon.app_handle());
                }
            });
        if let Some(picture) = app.default_window_icon() {
            icon = icon.icon(picture.clone());
        }
        icon.build(app)?;
        Ok(())
    };
    add().is_ok()
}

/// Forgaya is for Windows first. Only a test of the window acts as if there was an icon.
#[cfg(not(windows))]
pub fn add(_: &App) -> bool {
    cfg!(debug_assertions) && std::env::var_os("FORGAYA_TEST_TRAY").is_some()
}
