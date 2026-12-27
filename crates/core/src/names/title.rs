use std::sync::LazyLock;

use regex::Regex;

use super::clean::{pattern, readable, trim_title};
use super::episode::start_of_episode;

/// Words that only download names use. The title is always before them.
static RELEASE_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?ix)(?:^|[^\p{L}\d])(?:
            (?:480|540|576|720|1080|1440|2160|4320)[pi] | 4k | uhd | hdr(?:10)?(?:plus|\+)?
            | blu-?ray | b[dr]-?rip | bd-?remux | remux | web-?dl | web-?rip | hd-?tv(?:rip)?
            | hd-?rip | dvd-?rip | dvd-?scr | dvd[59]
            | [xh][ .]?26[45] | hevc | xvid | divx | 10bit | 8bit
            | aac(?:\d.*)? | ac3 | e-?ac3 | dts(?:-hd)? | ddp?\d.* | truehd | atmos
        )(?:[^\p{L}\d]|$)",
    )
});

/// Words about the edition. They count only at the end of a title, because
/// real titles can start with them.
static EDITION: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?ix)[\ (\[-]+(?:
            \d+(?:st|nd|rd|th)\ anniversary(?:\ edition)?
            | (?:the\ )?(?:director'?s|final|extended|theatrical|ultimate|special|collector'?s)
              \ (?:cut|edition|version)
            | extended | unrated | uncut | remastered | restored | imax | proper | repack
            | internal | limited | multi | web | cam | hdcam | hdts | cd\ ?\d | dis[ck]\ ?\d
        )[\ )\]]*$",
    )
});

static YEAR: LazyLock<Regex> = LazyLock::new(|| pattern(r"\d+"));

/// The first film was shown in the 1890s. Numbers after the last year, such as
/// the 2049 in a title, are not taken for one.
const YEARS: std::ops::RangeInclusive<u16> = 1895..=2039;

/// A title as read from a name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Title {
    pub(crate) name: String,
    pub(crate) year: Option<u16>,
}

/// Reads the title and year from the name of a movie, without its extension.
pub(crate) fn read_title(name: &str) -> Title {
    let name = readable(name);
    let release = RELEASE_WORDS
        .find(&name)
        .map_or(name.len(), |found| found.start());
    let years = years_in(&name);

    let before_release = years.iter().rev().find(|year| year.start < release);
    let starts_with_year = years
        .first()
        .filter(|year| trim_title(&name[..year.start]).is_empty());

    match before_release.or(years.first()) {
        // `Low Tide 2007 1080p`: the title is everything before the year.
        Some(year) if !trim_title(&name[..year.start]).is_empty() => Title {
            name: without_edition(&name[..year.start.min(release)]),
            year: Some(year.value),
        },
        // `1999 The Copper Sky`: the title is everything after it.
        Some(year) if starts_with_year.is_some() => {
            let after = without_edition(&name[year.end.min(release)..release]);
            if after.is_empty() {
                Title {
                    name: name[year.start..year.end].to_owned(),
                    year: None,
                }
            } else {
                Title {
                    name: after,
                    year: Some(year.value),
                }
            }
        }
        _ => Title {
            name: without_edition(&name[..release]),
            year: None,
        },
    }
}

/// Reads the title of a series from the name of its folder or of an episode.
pub(crate) fn series_title(name: &str) -> Title {
    static COMPLETE: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"(?i)[ (\[-]+(?:the )?complete(?: series)?[ )\]]*$"));

    let name = readable(name);
    let title = &name[..start_of_episode(&name).unwrap_or(name.len())];

    read_title(&COMPLETE.replace(title, ""))
}

/// The name of a folder that groups several movies.
pub(crate) fn collection_name(folder: &str) -> String {
    static SET_WORDS: LazyLock<Regex> = LazyLock::new(|| {
        pattern(
            r"(?ix)(?:[\ (\[-]+(?:the\ )?(?:complete\ )?
                (?:saga|collection|trilogy|duology|quadrilogy|anthology|box\ ?set|movies|complete)
            )+[\ )\]]*$",
        )
    });
    static YEARS_OF_SET: LazyLock<Regex> =
        LazyLock::new(|| pattern(r"[ (\[-]+(?:19|20)\d\d ?- ?(?:19|20)\d\d.*$"));

    let name = readable(folder);
    let name = YEARS_OF_SET.replace(&name, "");
    let title = read_title(&name).name;

    trim_title(&SET_WORDS.replace(&title, "")).to_owned()
}

struct Year {
    start: usize,
    end: usize,
    value: u16,
}

fn years_in(name: &str) -> Vec<Year> {
    YEAR.find_iter(name)
        .filter(|found| found.len() == 4)
        .filter(|found| {
            let before = name[..found.start()].chars().next_back();
            let after = name[found.end()..].chars().next();
            // `Night7ram(1995)1080p` has no space, but the brackets are enough.
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
        .filter_map(|found| {
            let value = found.as_str().parse().ok()?;
            YEARS.contains(&value).then_some(Year {
                start: found.start(),
                end: found.end(),
                value,
            })
        })
        .collect()
}

fn without_edition(title: &str) -> String {
    let mut title = trim_title(title);

    while let Some(edition) = EDITION.find(title) {
        title = trim_title(&title[..edition.start()]);
    }

    title.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(read: fn(&str) -> Title, cases: &[(&str, &str, Option<u16>)]) {
        let wrong: Vec<_> = cases
            .iter()
            .filter_map(|(name, title, year)| {
                let found = read(name);
                (found.name != *title || found.year != *year)
                    .then(|| format!("{name:?} gave {found:?}"))
            })
            .collect();

        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn release_names_give_the_title_and_the_year() {
        check(
            read_title,
            &[
                (
                    "Salt.Harbour.2016.1080p.BluRay.x264-[GRP.MX]",
                    "Salt Harbour",
                    Some(2016),
                ),
                ("Salt.Harbour.1080p.BluRay.x264.GRP", "Salt Harbour", None),
                ("Salt_Harbour_2016_720p", "Salt Harbour", Some(2016)),
                ("salt-harbour-2016-1080p", "salt harbour", Some(2016)),
                (
                    "Night7ram(1995)1080p.BrRip.x264.GRP",
                    "Night7ram",
                    Some(1995),
                ),
                (
                    "Paper.Moons.IV[1985]DvDrip-gRp",
                    "Paper Moons IV",
                    Some(1985),
                ),
                (
                    "Glass City (2016) (1080p BluRay x265 10bit Grp)",
                    "Glass City",
                    Some(2016),
                ),
                ("Glass City (1989) [1080p]", "Glass City", Some(1989)),
                ("Low Tide 2007 2160p UHD HDR10 HEVC", "Low Tide", Some(2007)),
                (
                    "Low.Tide.2025.1080p.WEBRip.x264.AAC-[GRP.MX]",
                    "Low Tide",
                    Some(2025),
                ),
            ],
        );
    }

    #[test]
    fn the_year_may_come_first() {
        check(
            read_title,
            &[
                ("1999 The Copper Sky", "The Copper Sky", Some(1999)),
                ("2003 Second Sun Vol 1", "Second Sun Vol 1", Some(2003)),
            ],
        );
    }

    #[test]
    fn a_number_in_the_title_is_not_the_year() {
        check(
            read_title,
            &[
                (
                    "Night.Tram.2049.2017.1080p.BluRay",
                    "Night Tram 2049",
                    Some(2017),
                ),
                ("Night Tram 2049", "Night Tram 2049", None),
                ("1917.2019.1080p.BluRay", "1917", Some(2019)),
                ("1917", "1917", None),
                ("2012.1080p.BluRay.x264", "2012", None),
                ("1984 (1984)", "1984", Some(1984)),
                ("Desert Radio 1984 (2020)", "Desert Radio 1984", Some(2020)),
                (
                    "The.Orchard.20th.Anniversary.Special.Return.2022.1080p",
                    "The Orchard 20th Anniversary Special Return",
                    Some(2022),
                ),
            ],
        );
    }

    #[test]
    fn words_about_the_edition_are_left_out() {
        check(
            read_title,
            &[
                (
                    "Quiet.Road.10th.Anniversary.Edition.1999.1080p",
                    "Quiet Road",
                    Some(1999),
                ),
                (
                    "Quiet Road (2000) REMASTERED 1080p 10bit",
                    "Quiet Road",
                    Some(2000),
                ),
                (
                    "Quiet.Road.Extended.Cut.2003.BluRay",
                    "Quiet Road",
                    Some(2003),
                ),
                ("Quiet.Road.Directors.Cut.1080p.WEB-DL", "Quiet Road", None),
                ("Uncut.Stones.2019.1080p", "Uncut Stones", Some(2019)),
            ],
        );
    }

    #[test]
    fn the_marks_of_download_sites_are_left_out() {
        check(
            read_title,
            &[
                (
                    "Glass City (2019) 1080p UHD [Org DDP 2.0 ~ 128Kbps] ESub ~ grp69.mkv - SomeDrive V3",
                    "Glass City",
                    Some(2019),
                ),
                (
                    "SiteName _ The.Long.Ferry.1994.2160p.MA.WEB-DL.ENG-DTS-HD.mkv",
                    "The Long Ferry",
                    Some(1994),
                ),
                (
                    "www.some-site.com - The Long Ferry 1994 720p",
                    "The Long Ferry",
                    Some(1994),
                ),
                (
                    "[SiteName] The Long Ferry (1994)",
                    "The Long Ferry",
                    Some(1994),
                ),
                (
                    "The.Long.Ferry.2001.1080p.BrRip.x264.GRP ( SECOND TRY)",
                    "The Long Ferry",
                    Some(2001),
                ),
            ],
        );
    }

    #[test]
    fn dots_and_hyphens_that_belong_to_the_title_stay() {
        check(
            read_title,
            &[
                ("Mr. Harbour 2009", "Mr. Harbour", Some(2009)),
                ("Sand-Man.2002.720p", "Sand-Man", Some(2002)),
                ("T.I.D.E.2015.1080p.BluRay", "T.I.D.E.", Some(2015)),
                (
                    "Copper.Sky...Part.1.2014.1080p",
                    "Copper Sky Part 1",
                    Some(2014),
                ),
                (
                    "Copper.Sky.-.Part.2.2015.1080p",
                    "Copper Sky - Part 2",
                    Some(2015),
                ),
            ],
        );
    }

    #[test]
    fn arabic_titles_are_read_too() {
        check(
            read_title,
            &[
                ("فيلم البحر (2008)", "فيلم البحر", Some(2008)),
                ("البحر.٢٠٠٨.1080p", "البحر", Some(2008)),
            ],
        );
    }

    #[test]
    fn a_name_with_no_title_gives_an_empty_one() {
        check(
            read_title,
            &[("1080p.BluRay.x264", "", None), ("---", "", None)],
        );
    }

    #[test]
    fn a_series_title_stops_at_the_season_or_episode() {
        check(
            series_title,
            &[
                ("Harbour Lights", "Harbour Lights", None),
                ("Harbour Lights (2013)", "Harbour Lights", Some(2013)),
                ("Harbour.Lights.S01.1080p.WEB-DL", "Harbour Lights", None),
                ("Harbour Lights Season 1-3 Complete", "Harbour Lights", None),
                (
                    "Harbour.Lights.S01E02.The.Tagger.1080p",
                    "Harbour Lights",
                    None,
                ),
                ("Harbour Lights 1x02", "Harbour Lights", None),
                ("Captain's Tide", "Captain's Tide", None),
                ("H.A.R.P", "H.A.R.P", None),
                ("7-2-7", "7-2-7", None),
                ("Sand-Men 97", "Sand-Men 97", None),
                ("مسلسل البحر الموسم الأول", "مسلسل البحر", None),
            ],
        );
    }

    #[test]
    fn a_collection_loses_the_words_that_only_say_it_is_one() {
        for (folder, name) in [
            ("Paper Moons", "Paper Moons"),
            ("Paper.Moons-The.Complete.Saga", "Paper Moons"),
            ("Paper Moons Collection (1999-2007) 1080p", "Paper Moons"),
            ("Paper Moons Trilogy", "Paper Moons"),
            ("Collection", "Collection"),
        ] {
            assert_eq!(collection_name(folder), name, "{folder:?}");
        }
    }
}
