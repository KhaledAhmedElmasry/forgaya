use crate::names::stem;

/// Puts the subtitles of a video in the order in which a player should offer them. An
/// English one is first, and one that has only the foreign parts comes after it.
#[must_use]
pub fn english_first(video: &str, mut subtitles: Vec<String>) -> Vec<String> {
    let video = stem(video).to_lowercase();
    subtitles.sort_by_cached_key(|path| {
        let name = stem(path).to_lowercase();
        // The title itself may have the word `English` in it.
        let words = name.strip_prefix(&video).unwrap_or(&name);
        let has = |wanted: &[&str]| {
            words
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| wanted.contains(&word))
        };
        (!has(&["en", "eng", "english"]), has(&["forced"]))
    });
    subtitles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ordered(video: &str, subtitles: &[&str]) -> Vec<String> {
        english_first(video, subtitles.iter().map(|&path| path.into()).collect())
    }

    #[test]
    fn an_english_subtitle_is_first_and_the_others_keep_their_order() {
        assert_eq!(
            ordered(
                "Paper Boats/Paper Boats.mkv",
                &[
                    "Paper Boats/Paper Boats.ar.srt",
                    "Paper Boats/Paper Boats.srt",
                    "Paper Boats/Subs/2_English.srt",
                    "Paper Boats/Subs/قوارب.srt",
                ]
            ),
            [
                "Paper Boats/Subs/2_English.srt",
                "Paper Boats/Paper Boats.ar.srt",
                "Paper Boats/Paper Boats.srt",
                "Paper Boats/Subs/قوارب.srt",
            ]
        );
    }

    #[test]
    fn a_full_one_is_before_one_with_only_the_foreign_parts() {
        assert_eq!(
            ordered("a.mkv", &["a.ar.srt", "a.eng.forced.srt", "a.en-US.srt"]),
            ["a.en-US.srt", "a.eng.forced.srt", "a.ar.srt"]
        );
    }

    #[test]
    fn english_in_the_title_says_nothing_about_the_subtitle() {
        assert_eq!(
            ordered(
                "English Harbor.mkv",
                &["English Harbor.ar.srt", "English Harbor.en.srt"]
            ),
            ["English Harbor.en.srt", "English Harbor.ar.srt"]
        );
    }
}
