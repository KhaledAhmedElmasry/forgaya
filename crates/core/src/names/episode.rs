use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::clean::{key, pattern, plain_digits, readable};

/// `S01E02`, `S1 E2`, `S01E02E03`, `S01E02-E03` and `S01E02-03`.
static SEASON_AND_EPISODE: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?ix)(?:^|[^\p{L}\d]) s(\d{1,2}) [\ ._-]* ep?(\d{1,4})
          (?: (?:[\ ._-]*e(\d{1,4})) | (?:-(\d{1,3})(?:[^\p{L}\d]|$)) )?",
    )
});
/// `1x02`
static CROSSED: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)(?:^|[^\p{L}\d])(\d{1,2})x(\d{2,3})(?:[^\p{L}\d]|$)"));
/// `Season 1 Episode 2`
static IN_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)(?:season|الموسم|موسم)[ ._-]*(\d{1,2})[^\p{L}\d].*?(?:episode|ep|الحلقة|حلقة)[ ._-]*(\d{1,4})",
    )
});
/// `Episode 2`, `Ep 2`, `E02`
static EPISODE_ONLY: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"(?i)(?:^|[^\p{L}\d])(?:episode|ep|e|الحلقة|حلقة)[ ._-]*(\d{1,4})(?:[^\p{L}\d]|$)")
});
/// `Season 1`, `S01`
static SEASON_ONLY: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"(?i)(?:^|[^\p{L}\d])(?:season|series|s|الموسم|موسم)[ ._-]*(\d{1,2})(?:[^\p{L}\d]|$)")
});
/// `S01-S03`, `Seasons 1-3`
static MANY_SEASONS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)(?:^|[^\p{L}\d])(?:seasons?[ ._-]*|s)\d{1,2} ?(?:-|to) ?(?:s|season )?\d{1,2}(?:[^\p{L}\d]|$)",
    )
});
static ARABIC_SEASON: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?:الموسم|موسم)\s+(الأول|الاول|الثاني|الثالث|الرابع|الخامس|السادس|السابع|الثامن|التاسع|العاشر)",
    )
});

/// Where a file sits in a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EpisodeCode {
    /// `None` when the name gives only the number of the episode.
    pub(crate) season: Option<u16>,
    pub(crate) first: u16,
    /// The same as `first`, unless one file holds several episodes.
    pub(crate) last: u16,
}

/// Reads codes such as `S01E02`, `1x02`, `Episode 2` or `الحلقة ٢`.
pub(crate) fn episode_code(name: &str) -> Option<EpisodeCode> {
    let name = plain_digits(name);

    if let Some(found) = SEASON_AND_EPISODE.captures(&name) {
        let first = number(&found, 2)?;
        let last = number(&found, 3)
            .or_else(|| number(&found, 4))
            .filter(|last| (first..first + 10).contains(last))
            .unwrap_or(first);

        return Some(EpisodeCode {
            season: number(&found, 1),
            first,
            last,
        });
    }

    let one = |season, episode| EpisodeCode {
        season,
        first: episode,
        last: episode,
    };

    for with_season in [&CROSSED, &IN_WORDS] {
        if let Some(found) = with_season.captures(&name) {
            return Some(one(number(&found, 1), number(&found, 2)?));
        }
    }

    let found = EPISODE_ONLY.captures(&name)?;
    Some(one(arabic_season(&name), number(&found, 1)?))
}

/// Reads a number that stands alone, as in `Harbour Lights - 05`.
///
/// `series` is left out first, because its name can hold numbers of its own.
pub(crate) fn bare_episode(name: &str, series: &str) -> Option<u16> {
    static BRACKETS: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"\[[^\]]*\]|\([^)]*\)|(?i)\b\d{3,4}[pi]\b.*$"));
    static DATE: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:19|20)\d\d[ ._-]\d\d[ ._-]\d\d"));
    static AFTER_DASH: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:^| )-+ ?(\d{1,4})(?: |$)"));
    static ALONE: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:^| )(\d{1,4})(?: |$)"));

    if DATE.is_match(name) {
        return None;
    }

    let name = BRACKETS.replace_all(name, " ");
    let name = after_series(&name, series);
    let name = readable(name.trim());
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");

    [&AFTER_DASH, &ALONE]
        .into_iter()
        .find_map(|found| found.captures(&name))
        .and_then(|found| number(&found, 1))
        .filter(|episode| !(1895..=2039).contains(episode))
}

/// What is left of a name after the title of the series at its start.
fn after_series<'a>(name: &'a str, series: &str) -> &'a str {
    let series = key(series);
    let mut so_far = String::new();

    if series.is_empty() {
        return name;
    }

    for (at, c) in name.char_indices() {
        so_far.push_str(&key(c.encode_utf8(&mut [0; 4])));
        if so_far == series {
            let rest = &name[at + c.len_utf8()..];
            let is_whole_word = !rest.starts_with(char::is_alphanumeric);
            return if is_whole_word { rest } else { name };
        }
        if !series.starts_with(&so_far) {
            break;
        }
    }

    name
}

/// Reads the season from the name of a folder. Specials are season 0.
pub(crate) fn season_of_folder(name: &str) -> Option<u16> {
    let name = plain_digits(name);
    let trimmed = name.trim();

    if trimmed.eq_ignore_ascii_case("specials") || trimmed.eq_ignore_ascii_case("special") {
        return Some(0);
    }
    if let Ok(number) = trimmed.parse::<u16>() {
        return (number < 100).then_some(number);
    }
    if MANY_SEASONS.is_match(trimmed) {
        return None;
    }

    SEASON_ONLY
        .captures(trimmed)
        .and_then(|found| number(&found, 1))
        .or_else(|| arabic_season(trimmed))
        .or_else(|| episode_code(trimmed)?.season)
}

/// Where the season or episode starts in a name, which is where the title ends.
pub(super) fn start_of_episode(name: &str) -> Option<usize> {
    [
        &*SEASON_AND_EPISODE,
        &CROSSED,
        &IN_WORDS,
        &MANY_SEASONS,
        &SEASON_ONLY,
        &ARABIC_SEASON,
        &EPISODE_ONLY,
    ]
    .into_iter()
    .filter_map(|code| code.find(name))
    .map(|found| found.start())
    .min()
}

fn arabic_season(name: &str) -> Option<u16> {
    let found = ARABIC_SEASON.captures(name)?;

    Some(match found.get(1)?.as_str() {
        "الأول" | "الاول" => 1,
        "الثاني" => 2,
        "الثالث" => 3,
        "الرابع" => 4,
        "الخامس" => 5,
        "السادس" => 6,
        "السابع" => 7,
        "الثامن" => 8,
        "التاسع" => 9,
        _ => 10,
    })
}

fn number(found: &Captures, group: usize) -> Option<u16> {
    found.get(group)?.as_str().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_common_way_to_write_an_episode_is_read() {
        let one = |season, episode| Some((season, episode, episode));

        for (name, expected) in [
            ("Harbour.Lights.S01E02.The.Tagger.1080p", one(Some(1), 2)),
            (
                "Harbour Lights (2013) - S01E12 - Bandit (1080p)",
                one(Some(1), 12),
            ),
            ("Harbour Lights S9E10", one(Some(9), 10)),
            ("H.A.R.P.-S3E16-1080P", one(Some(3), 16)),
            ("H.A.R.P.-S4E1-720P", one(Some(4), 1)),
            ("H.A.R.P.S05E03.27.David.1080p", one(Some(5), 3)),
            ("7-2-7.S10E03.1080p.", one(Some(10), 3)),
            ("S9E15", one(Some(9), 15)),
            ("Harbour Lights S01 E02", one(Some(1), 2)),
            ("Harbour Lights s01.e02", one(Some(1), 2)),
            ("Harbour Lights 1x02", one(Some(1), 2)),
            ("Harbour Lights Season 2 Episode 11", one(Some(2), 11)),
            ("Harbour Lights Ep 07", one(None, 7)),
            ("Episode 12", one(None, 12)),
            ("E05", one(None, 5)),
            ("البحر الموسم 2 الحلقة 5", one(Some(2), 5)),
            ("الحلقة ١٢", one(None, 12)),
            ("Harbour.Lights.S01E01E02.1080p", Some((Some(1), 1, 2))),
            ("Harbour.Lights.S01E01-E03.1080p", Some((Some(1), 1, 3))),
            ("Harbour.Lights.S01E01-03.1080p", Some((Some(1), 1, 3))),
            ("Harbour Lights S01E02 - 3 Days", one(Some(1), 2)),
            ("Harbour Lights 1920x1080", None),
            ("Harbour Lights", None),
        ] {
            let found = episode_code(name).map(|code| (code.season, code.first, code.last));
            assert_eq!(found, expected, "{name:?}");
        }
    }

    #[test]
    fn a_number_that_stands_alone_is_the_episode() {
        for (name, expected) in [
            ("05", Some(5)),
            ("05 - The Tagger", Some(5)),
            ("05.The.Tagger.1080p", Some(5)),
            ("Harbour Lights - 05", Some(5)),
            ("[Grp] Harbour Lights - 105 [1080p][ABCD1234]", Some(105)),
            ("Harbour Lights 05", Some(5)),
            ("Harbour.Lights.102.hdtv", Some(102)),
            ("Harbour Lights - 05 - Part 2", Some(5)),
            ("Harbour Lights 1080p", None),
            ("Harbour Lights 2013", None),
            ("Harbour Lights 2020-01-15", None),
            ("Harbour Lights", None),
        ] {
            assert_eq!(bare_episode(name, "Harbour Lights"), expected, "{name:?}");
        }
    }

    #[test]
    fn numbers_in_the_name_of_the_series_are_not_episodes() {
        assert_eq!(bare_episode("24 - 05", "24"), Some(5));
        assert_eq!(bare_episode("24", "24"), None);
        assert_eq!(bare_episode("7-2-7 03", "7-2-7"), Some(3));
        assert_eq!(bare_episode("Sand-Men 97", "Sand-Men 97"), None);
    }

    #[test]
    fn season_folders_are_read() {
        for (folder, expected) in [
            ("Season 1", Some(1)),
            ("season 01", Some(1)),
            ("Season 10", Some(10)),
            ("S02", Some(2)),
            ("3", Some(3)),
            (
                "[Part 1] Harbour Lights (2013) Season 3 S03 (1080p WEB-DL)",
                Some(3),
            ),
            ("Harbour.Lights.S04.1080p", Some(4)),
            ("Harbour.Lights.S01E02", Some(1)),
            ("Specials", Some(0)),
            ("Season 0", Some(0)),
            ("الموسم 2", Some(2)),
            ("الموسم الثالث", Some(3)),
            ("Harbour Lights S01-S03", None),
            ("Harbour Lights Seasons 1-3", None),
            ("Harbour Lights", None),
            ("1080p", None),
            ("Subtitles", None),
        ] {
            assert_eq!(season_of_folder(folder), expected, "{folder:?}");
        }
    }
}
