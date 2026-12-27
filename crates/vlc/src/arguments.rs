use std::ffi::OsString;

use forgaya_actions::PlayRequest;

use crate::endpoint::Endpoint;

/// The words VLC is started with.
pub(crate) fn arguments(request: &PlayRequest, endpoint: &Endpoint) -> Vec<OsString> {
    let start_at = request.start_at;

    let mut arguments: Vec<OsString> = [
        // A new window, even when the viewer's VLC is set to use only one.
        "--no-one-instance".into(),
        // Forgaya decides where to resume, so VLC must not ask or decide.
        "--qt-continue=0".into(),
        "--play-and-exit".into(),
        "--extraintf=http".into(),
        "--http-host=127.0.0.1".into(),
        format!("--http-port={}", endpoint.port),
        format!("--http-password={}", endpoint.password),
        format!(
            "--start-time={}.{:03}",
            start_at.as_secs(),
            start_at.subsec_millis()
        ),
    ]
    .into_iter()
    .map(OsString::from)
    .collect();

    arguments.push(request.video.clone().into_os_string());
    arguments
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    fn arguments_for(start_at: Duration) -> Vec<String> {
        let request = PlayRequest {
            video: PathBuf::from("/films/فيلم & one (2020).mkv"),
            start_at,
        };
        let endpoint = Endpoint {
            port: 45_111,
            password: "secret".into(),
        };

        arguments(&request, &endpoint)
            .into_iter()
            .map(|a| a.into_string().unwrap())
            .collect()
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

    #[test]
    fn vlc_starts_at_the_saved_position() {
        let arguments = arguments_for(Duration::from_millis(1_660_500));

        assert_eq!(value_of(&arguments, "--start-time"), Some("1660.500"));
    }

    #[test]
    fn the_video_is_the_last_word_and_its_name_is_untouched() {
        let arguments = arguments_for(Duration::ZERO);

        assert_eq!(
            arguments.last().map(String::as_str),
            Some("/films/فيلم & one (2020).mkv")
        );
    }
}
