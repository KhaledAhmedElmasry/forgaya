//! The words that the viewer reads outside the window. They are in the same file as those of
//! the screens.

use std::sync::LazyLock;

use serde_json::Value;

static WORDS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/shared/text/en.json")).unwrap_or_default()
});

/// The words at `place`, such as `tray.open`, with `{{name}}` replaced by each value.
pub fn words(place: &str, values: &[(&str, &str)]) -> String {
    let found = place.split('.').fold(&*WORDS, |part, name| &part[name]);
    let found = found.as_str().unwrap_or(place).to_owned();
    values.iter().fold(found, |words, (name, value)| {
        words.replace(&format!("{{{{{name}}}}}"), value)
    })
}
