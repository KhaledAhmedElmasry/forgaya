//! The viewer’s own browser.

/// Shows a page in it. The answer is whether it opened.
pub fn open(page: &str) -> bool {
    #[cfg(debug_assertions)]
    if std::env::var_os("FORGAYA_TEST_DATA").is_some() {
        return tell_test(page);
    }
    open::that_detached(page).is_ok()
}

/// A test of the window has no browser. It finds the address in a file, and goes there
/// itself. Without the file, it is as if no browser opens.
#[cfg(debug_assertions)]
fn tell_test(page: &str) -> bool {
    std::env::var_os("FORGAYA_TEST_BROWSER").is_some_and(|file| std::fs::write(file, page).is_ok())
}
