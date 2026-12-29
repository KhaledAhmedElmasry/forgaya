use std::ffi::OsString;
use std::path::{Path, PathBuf};

use forgaya_actions::PlayRequest;

use crate::address::file_address;
use crate::endpoint::Endpoint;

/// Windows allows about 32,000 letters in all. The subtitles after this are left out.
const LONGEST_SUBTITLES: usize = 20_000;

/// The words VLC is started with.
pub(crate) fn arguments(request: &PlayRequest, endpoint: &Endpoint) -> Vec<OsString> {
    let start_at = request.start_at;

    let mut arguments: Vec<OsString> = [
        // A new window, even when the viewer's VLC is set to use only one.
        "--no-one-instance".into(),
        // Forgaya decides where to resume, so VLC must not ask or decide.
        "--qt-continue=0".into(),
        // The viewer may have set VLC to repeat, to stay on the last picture, or to open
        // without playing. Then it would not close at the end.
        "--no-loop".into(),
        "--no-repeat".into(),
        "--input-repeat=0".into(),
        "--no-play-and-pause".into(),
        "--playlist-autostart".into(),
        "--play-and-exit".into(),
        // It makes the list of pictures anew in its memory, when a damaged AVI has none. By
        // itself it asks first. The file stays as it is.
        "--avi-index=3".into(),
        "--extraintf=http".into(),
        "--http-host=127.0.0.1".into(),
        format!("--http-port={}", endpoint.port),
        format!("--http-password={}", endpoint.password),
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    arguments.push(request.video.clone().into_os_string());

    // What begins with a colon is only about the video before it, and not about another
    // one that the viewer opens in the same window.
    arguments.push(
        format!(
            ":start-time={}.{:03}",
            start_at.as_secs(),
            start_at.subsec_millis()
        )
        .into(),
    );
    if !request.subtitles.is_empty() {
        // VLC would find some of them by itself too, and offer those twice.
        arguments.push(":no-sub-autodetect-file".into());
        arguments.push(format!(":input-slave={}", subtitles(&request.subtitles)).into());
    }
    arguments
}

/// All subtitles in the one word that VLC takes for them. It shows the first one.
fn subtitles(files: &[PathBuf]) -> String {
    let mut all = String::new();
    for file in files {
        let address = file_address(&with_index(file));
        if all.len() + address.len() > LONGEST_SUBTITLES {
            break;
        }
        if !all.is_empty() {
            all.push('#');
        }
        all.push_str(&address);
    }
    all
}

/// The subtitles of a DVD are two files, and VLC needs the one that lists the lines.
fn with_index(file: &Path) -> PathBuf {
    let is_sub = file
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("sub"));
    let index = file.with_extension("idx");

    if is_sub && index.is_file() {
        index
    } else {
        file.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn arguments_of(request: &PlayRequest) -> Vec<String> {
        let endpoint = Endpoint {
            port: 45_111,
            password: "secret".into(),
        };

        arguments(request, &endpoint)
            .into_iter()
            .map(|a| a.into_string().unwrap())
            .collect()
    }

    fn arguments_for(start_at: Duration) -> Vec<String> {
        arguments_of(&PlayRequest {
            video: PathBuf::from("/films/فيلم & one (2020).mkv"),
            start_at,
            ..PlayRequest::default()
        })
    }

    fn arguments_with(subtitles: Vec<PathBuf>) -> Vec<String> {
        arguments_of(&PlayRequest {
            video: PathBuf::from("/films/film.mkv"),
            subtitles,
            ..PlayRequest::default()
        })
    }

    fn value_of<'a>(arguments: &'a [String], name: &str) -> Option<&'a str> {
        arguments
            .iter()
            .find_map(|a| a.strip_prefix(name)?.strip_prefix('='))
    }

    #[test]
    fn vlc_answers_only_this_computer_and_only_with_the_password() {
        let arguments = arguments_for(Duration::ZERO);

        assert_eq!(value_of(&arguments, "--extraintf"), Some("http"));
        assert_eq!(value_of(&arguments, "--http-host"), Some("127.0.0.1"));
        assert_eq!(value_of(&arguments, "--http-port"), Some("45111"));
        assert_eq!(value_of(&arguments, "--http-password"), Some("secret"));
    }

    /// What is only about the video comes after it.
    fn about_the_video(arguments: &[String]) -> &[String] {
        let video = arguments
            .iter()
            .position(|word| word.starts_with("/films/"));
        &arguments[video.expect("the video is one of the words") + 1..]
    }

    #[test]
    fn the_name_of_the_video_is_untouched() {
        let arguments = arguments_for(Duration::ZERO);

        assert!(arguments.contains(&"/films/فيلم & one (2020).mkv".to_owned()));
    }

    #[test]
    fn the_saved_position_is_only_for_this_video() {
        let arguments = arguments_for(Duration::from_millis(1_660_500));

        assert_eq!(about_the_video(&arguments), [":start-time=1660.500"]);
    }

    #[test]
    fn all_subtitles_go_to_vlc_in_their_order_and_none_twice() {
        let arguments = arguments_with(vec![
            PathBuf::from("/films/a, b & c #1.en.srt"),
            PathBuf::from("/films/صوت.srt"),
        ]);

        assert_eq!(
            about_the_video(&arguments)[1..],
            [
                ":no-sub-autodetect-file",
                ":input-slave=file:///films/a%2C%20b%20%26%20c%20%231.en.srt\
                 #file:///films/%D8%B5%D9%88%D8%AA.srt",
            ]
        );
    }

    #[test]
    fn vlc_repairs_a_damaged_video_by_itself_and_only_that() {
        let arguments = arguments_for(Duration::ZERO);

        assert_eq!(value_of(&arguments, "--avi-index"), Some("3"));
    }

    #[test]
    fn the_words_never_get_too_long_for_windows() {
        let many = (0..1000).map(|n| PathBuf::from(format!("/films/{n} قوارب.srt")));

        let arguments = arguments_with(many.collect());

        let length: usize = arguments.iter().map(String::len).sum();
        assert!((15_000..30_000).contains(&length), "{length}");
        assert!(!arguments.last().unwrap().ends_with('#'));
    }

    #[test]
    fn of_the_two_files_of_dvd_subtitles_vlc_gets_the_one_it_needs() {
        let folder = tempfile::tempdir().unwrap();
        let file = |name| {
            let file = folder.path().join(name);
            std::fs::write(&file, "").unwrap();
            file
        };
        let (dvd, index) = (file("dvd.SUB"), file("dvd.idx"));
        let text = file("text.sub");

        let words = arguments_with(vec![dvd, text.clone()]);

        assert_eq!(
            words.last().unwrap(),
            &format!(
                ":input-slave={}#{}",
                file_address(&index),
                file_address(&text)
            )
        );
    }
}
