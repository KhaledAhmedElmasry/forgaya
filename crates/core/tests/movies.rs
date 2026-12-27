//! The movies folder, in the shapes people really keep it in. All titles are made up.

mod common;

use common::{files, unclear};
use forgaya_core::{Library, UnclearReason, sort_library};

fn movies(paths: &[&str]) -> Library {
    sort_library(&files(paths), &[])
}

/// Each movie as `Set > Title (year) xversions`.
fn titles(library: &Library) -> Vec<String> {
    library
        .movies
        .iter()
        .map(|movie| {
            let set = movie
                .collection
                .as_ref()
                .map_or(String::new(), |set| format!("{set} > "));
            let year = movie
                .year
                .map_or(String::new(), |year| format!(" ({year})"));
            let versions = match movie.versions.len() {
                1 => String::new(),
                n => format!(" x{n}"),
            };
            format!("{set}{}{year}{versions}", movie.title)
        })
        .collect()
}

#[test]
fn a_movie_may_sit_directly_in_the_folder_or_in_its_own() {
    let library = movies(&[
        "Salt.Harbour.2016.1080p.BluRay.x264-[GRP].mp4",
        "1999 The Copper Sky/The.Copper.Sky.1999.1080p.BrRip.x264.GRP.mp4",
        "1999 The Copper Sky/poster.jpg",
        "1999 The Copper Sky/1999.bmp",
    ]);

    assert_eq!(
        titles(&library),
        ["Salt Harbour (2016)", "The Copper Sky (1999)"]
    );
    assert_eq!(unclear(&library), []);
}

#[test]
fn the_file_is_trusted_on_the_year_and_the_folder_fills_what_it_lacks() {
    let library = movies(&[
        "2001 Quiet Road/Quiet Road (2000) REMASTERED 1080p 10bit BluRay.mkv",
        "2012 Paper Moons/Paper.Moons.1080p.BluRay.x264.GRP.mp4",
        "Glass City/Glass.City.1994.720p.mkv",
        "Low Tide (2007)/movie.mkv",
    ]);

    assert_eq!(
        titles(&library),
        [
            "Glass City (1994)",
            "Low Tide (2007)",
            "Paper Moons (2012)",
            "Quiet Road (2000)"
        ]
    );
}

#[test]
fn a_folder_with_several_movies_is_a_set() {
    let library = movies(&[
        "Paper.Moons-The.Complete.Saga/1976 Paper Moons 1/Paper.Moons.1976.1080p.mp4",
        "Paper.Moons-The.Complete.Saga/1979 Paper Moons 2/Paper.Moons.II.1979.1080p.mp4",
        "Paper.Moons-The.Complete.Saga/1985 Paper Moons 4/Paper.Moons.IV[1985]DvDrip-gRp.avi",
        "Second Sun/Second.Sun.Vol.1.2003.1080p.mp4",
        "Second Sun/Second.Sun.Vol.2.2004.1080p.mp4",
        "Night Tram/Night.Tram.2011.mkv",
    ]);

    assert_eq!(
        titles(&library),
        [
            "Night Tram (2011)",
            "Paper Moons > Paper Moons (1976)",
            "Paper Moons > Paper Moons II (1979)",
            "Paper Moons > Paper Moons IV (1985)",
            "Second Sun > Second Sun Vol 1 (2003)",
            "Second Sun > Second Sun Vol 2 (2004)",
        ]
    );
}

#[test]
fn copies_of_one_movie_are_versions_of_it() {
    let library = movies(&[
        "Low Tide (2007)/Low.Tide.2007.720p.mkv",
        "Low Tide (2007)/Low.Tide.2007.1080p.mkv",
        "Low.Tide.2007.2160p.UHD.mkv",
        "The Orchard (2003)/CD1/the.orchard.cd1.avi",
        "The Orchard (2003)/CD2/the.orchard.cd2.avi",
    ]);

    assert_eq!(
        titles(&library),
        ["Low Tide (2007) x3", "The Orchard (2003) x2"]
    );
}

#[test]
fn a_remake_is_another_movie() {
    let library = movies(&["Desert Radio (1984).mkv", "Desert Radio (2021).mkv"]);

    assert_eq!(
        titles(&library),
        ["Desert Radio (1984)", "Desert Radio (2021)"]
    );
}

#[test]
fn samples_trailers_and_extras_are_ignored() {
    let library = movies(&[
        "Low Tide (2007)/Low.Tide.2007.1080p.mkv",
        "Low Tide (2007)/Low.Tide.2007.1080p-sample.mkv",
        "Low Tide (2007)/Sample/lt-sample.mkv",
        "Low Tide (2007)/Low Tide - Trailer.mp4",
        "Low Tide (2007)/Extras/Making of.mkv",
        "Trailer Park Tales 2006.mkv",
    ]);

    assert_eq!(
        titles(&library),
        ["Low Tide (2007)", "Trailer Park Tales (2006)"]
    );
    assert_eq!(unclear(&library), []);
}

#[test]
fn nothing_that_might_be_a_video_disappears_silently() {
    let library = movies(&[
        "Low Tide (2007)/Low Tide.mkv",
        "Low Tide (2007)/interview with the crew.mkv",
        "1080p.BluRay.mkv",
        "Old Disc/VIDEO_TS/VTS_01_1.VOB",
        "Old Disc/VIDEO_TS/VTS_01_2.VOB",
        "Big.Zip.2010.zip",
        "Low Tide (2007)/low-tide_arabic.zip",
    ]);

    assert_eq!(titles(&library), ["Low Tide (2007)"]);
    assert_eq!(
        unclear(&library),
        [
            ("1080p.BluRay.mkv", UnclearReason::NoTitle),
            ("Big.Zip.2010.zip", UnclearReason::Zipped),
            (
                "Low Tide (2007)/interview with the crew.mkv",
                UnclearReason::BesideMovie
            ),
            ("Old Disc", UnclearReason::Disc),
        ]
    );
}

#[test]
fn subtitles_are_found_beside_the_movie_and_in_any_folder_below_it() {
    let library = movies(&[
        "Salt.Harbour.2016.1080p.mkv",
        "Salt.Harbour.2016.1080p.srt",
        "Salt.Harbour.2016.1080p.ar.srt",
        "Night.Tram.2011.mkv",
        "Night.Tram.2011.en.srt",
        "Low Tide (2007)/Low.Tide.2007.mp4",
        "Low Tide (2007)/Low.Tide.2007.srt",
        "Low Tide (2007)/New folder/other name.srt",
        "Low Tide (2007)/Subs/English.srt",
    ]);

    let subtitles: Vec<_> = library
        .movies
        .iter()
        .map(|movie| (movie.title.as_str(), movie.versions[0].subtitles.clone()))
        .collect();
    assert_eq!(
        subtitles,
        [
            (
                "Low Tide",
                vec![
                    "Low Tide (2007)/Low.Tide.2007.srt".to_owned(),
                    "Low Tide (2007)/New folder/other name.srt".to_owned(),
                    "Low Tide (2007)/Subs/English.srt".to_owned(),
                ]
            ),
            ("Night Tram", vec!["Night.Tram.2011.en.srt".to_owned()]),
            (
                "Salt Harbour",
                vec![
                    "Salt.Harbour.2016.1080p.ar.srt".to_owned(),
                    "Salt.Harbour.2016.1080p.srt".to_owned(),
                ]
            ),
        ]
    );
}

#[test]
fn a_set_does_not_mix_the_subtitles_of_its_movies() {
    let library = movies(&[
        "Second Sun/2003 Second Sun Vol 1/Second.Sun.Vol.1.2003.mp4",
        "Second Sun/2003 Second Sun Vol 1/New folder/a.srt",
        "Second Sun/2004 Second Sun Vol 2/Second.Sun.Vol.2.2004.mp4",
        "Second Sun/2004 Second Sun Vol 2/New folder/b.srt",
        "Second Sun/unknown.srt",
    ]);

    let subtitles: Vec<_> = library
        .movies
        .iter()
        .flat_map(|movie| movie.versions[0].subtitles.clone())
        .collect();
    assert_eq!(
        subtitles,
        [
            "Second Sun/2003 Second Sun Vol 1/New folder/a.srt",
            "Second Sun/2004 Second Sun Vol 2/New folder/b.srt",
        ]
    );
}
