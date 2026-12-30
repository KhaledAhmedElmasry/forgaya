//! Shows new episodes as notices of Windows. If the viewer switched them off in Windows, or it
//! can not show them, they are still in the list.

use std::path::PathBuf;

use forgaya_actions::Notice;
use tauri::AppHandle;

use crate::words::words;

/// More than this at once become one, so they do not cover the screen.
const MOST: usize = 3;
/// What the website writes before the name of a series.
const BEFORE_THE_NAME: &str = "New Episode: ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopNotice {
    title: String,
    words: String,
    picture: Option<PathBuf>,
}

/// What to show for new notices. `picture_of` gives the poster of a series, if there is one.
pub fn notices_for(
    notices: &[Notice],
    picture_of: impl Fn(u32) -> Option<PathBuf>,
) -> Vec<DesktopNotice> {
    if notices.len() > MOST {
        let count = notices.len().to_string();
        return vec![DesktopNotice {
            title: words("notifications.several", &[("count", &count)]),
            words: words("notifications.severalText", &[]),
            picture: None,
        }];
    }
    let one = |notice: &Notice| DesktopNotice {
        title: notice
            .title
            .strip_prefix(BEFORE_THE_NAME)
            .unwrap_or(&notice.title)
            .to_owned(),
        words: words_about(notice),
        picture: notice.series.and_then(&picture_of),
    };
    notices.iter().map(one).collect()
}

/// The same words as on the page of the notices.
fn words_about(notice: &Notice) -> String {
    let Some(place) = notice.episode else {
        return notice.words.clone();
    };
    let (season, episode) = (place.season.to_string(), place.episode.to_string());
    let name = notice.episode_name.as_deref().unwrap_or_default();
    let is_first = place.episode == 1;
    let words_at = match (is_first, name.is_empty()) {
        (true, true) => "notifications.seasonStarts",
        (true, false) => "notifications.seasonStartsNamed",
        (false, true) => "notifications.episodeOut",
        (false, false) => "notifications.episodeOutNamed",
    };
    words(
        words_at,
        &[("season", &season), ("episode", &episode), ("name", name)],
    )
}

/// Shows them. `press` is called when the viewer presses one.
#[cfg_attr(not(windows), allow(clippy::needless_pass_by_value))]
pub fn show(app: &AppHandle, notices: Vec<DesktopNotice>, press: fn(&AppHandle)) {
    #[cfg(debug_assertions)]
    if let Some(file) = std::env::var_os("FORGAYA_TEST_DESKTOP") {
        return tell_test(&PathBuf::from(file), &notices);
    }
    #[cfg(windows)]
    for notice in notices {
        // If Windows says no, the list still has it.
        let _ = show_one(app, &notice, press);
    }
    #[cfg(not(windows))]
    let _ = (app, notices, press);
}

#[cfg(windows)]
fn show_one(
    app: &AppHandle,
    notice: &DesktopNotice,
    press: fn(&AppHandle),
) -> tauri_winrt_notification::Result<()> {
    use tauri_winrt_notification::{IconCrop, Toast};

    // The installer gives the icon in the start menu this name too, and Windows shows only
    // notices of an app that is there.
    let mut toast = Toast::new(&app.config().identifier)
        .title(&notice.title)
        .text1(&notice.words);
    if let Some(picture) = &notice.picture {
        toast = toast.icon(picture, IconCrop::Square, &notice.title);
    }
    let app = app.clone();
    toast
        .on_activated(move |_| {
            press(&app);
            Ok(())
        })
        .show()
}

/// A test of the window reads what would show, line by line.
#[cfg(debug_assertions)]
fn tell_test(file: &std::path::Path, notices: &[DesktopNotice]) {
    use std::io::Write as _;

    let file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(file);
    if let Ok(mut file) = file {
        for DesktopNotice { title, words, .. } in notices {
            let _ = writeln!(file, "{title} | {words}");
        }
    }
}

#[cfg(test)]
mod tests {
    use forgaya_core::EpisodePlace;

    use super::*;

    fn notice(episode: Option<(u16, u16)>, name: Option<&str>) -> Notice {
        Notice {
            id: "one".to_owned(),
            series: Some(202),
            title: "New Episode: Northern Lights".to_owned(),
            words: "In the words of the website.".to_owned(),
            episode: episode.map(|(season, episode)| EpisodePlace { season, episode }),
            episode_name: name.map(str::to_owned),
            is_read: false,
            made_at: 1,
        }
    }

    #[test]
    fn a_new_episode_says_which_one_with_its_poster() {
        let picture = |series| (series == 202).then(|| PathBuf::from("aurora.jpg"));
        let words = |episode, name| {
            let shown = notices_for(&[notice(episode, name)], picture);
            assert_eq!(shown.len(), 1);
            assert_eq!(shown[0].title, "Northern Lights");
            assert_eq!(shown[0].picture, Some(PathBuf::from("aurora.jpg")));
            shown[0].words.clone()
        };

        assert_eq!(
            words(Some((3, 6)), Some("The Quiet Hour")),
            "Season 3, episode 6 is out: The Quiet Hour"
        );
        assert_eq!(words(Some((3, 6)), None), "Season 3, episode 6 is out");
        assert_eq!(words(Some((2, 1)), None), "Season 2 has started");
        assert_eq!(
            words(Some((2, 1)), Some("Home")),
            "Season 2 has started: Home"
        );
        assert_eq!(words(None, None), "In the words of the website.");
    }

    #[test]
    fn many_at_once_become_one() {
        let many = vec![notice(Some((1, 2)), None); 4];

        let shown = notices_for(&many, |_| None);

        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].title, "4 new episodes");
        assert_eq!(notices_for(&many[1..], |_| None).len(), 3);
    }
}
