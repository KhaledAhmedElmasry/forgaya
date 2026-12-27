//! A library that does not exist: made-up titles, named the messy way real
//! files are, in empty files.

use std::fs::{self, File};
use std::io;
use std::path::Path;

const FIRST: [&str; 40] = [
    "Paper",
    "Silent",
    "Golden",
    "Broken",
    "Hidden",
    "Winter",
    "Copper",
    "Distant",
    "Crooked",
    "Velvet",
    "Hollow",
    "Burning",
    "Quiet",
    "Scarlet",
    "Frozen",
    "Wandering",
    "Northern",
    "Iron",
    "Pale",
    "Restless",
    "Amber",
    "Forgotten",
    "Thirsty",
    "Glass",
    "Electric",
    "Lonely",
    "Marble",
    "Rusty",
    "Sleeping",
    "Stolen",
    "Tangled",
    "Twelve",
    "Unwritten",
    "Wild",
    "Wooden",
    "Yellow",
    "Foggy",
    "Gentle",
    "Humble",
    "Jagged",
];
const SECOND: [&str; 40] = [
    "Boats",
    "Lantern",
    "Harbor",
    "Orchard",
    "Compass",
    "Bridge",
    "Letters",
    "Garden",
    "Mirror",
    "Station",
    "Tide",
    "Meadow",
    "Clock",
    "Island",
    "Ladder",
    "Kettle",
    "Mountain",
    "Violin",
    "Window",
    "Umbrella",
    "Carousel",
    "Railway",
    "Lighthouse",
    "Library",
    "Desert",
    "Engine",
    "Feather",
    "Bakery",
    "Circus",
    "Dune",
    "Echo",
    "Ferry",
    "Glacier",
    "Horizon",
    "Inn",
    "Jungle",
    "Kite",
    "Lagoon",
    "Mill",
    "Needle",
];

/// How much to make. The first series has this many episodes in one season.
pub struct Size {
    pub movies: usize,
    pub series: usize,
    pub episodes: usize,
}

const LONGEST_SERIES: usize = 200;
const LONGEST_SEASON: usize = 12;

/// Makes the videos in `folder`, with their subtitles.
pub fn make(folder: &Path, size: &Size) -> io::Result<()> {
    fs::create_dir_all(folder.join("Movies"))?;
    fs::create_dir_all(folder.join("Series"))?;

    let mut made = 0;
    let mut number = 0;
    while made < size.movies {
        made += make_movie(&folder.join("Movies"), number, size.movies - made)?;
        number += 1;
    }

    let longest = LONGEST_SERIES.min(size.episodes);
    let mut left = size.episodes - longest;
    for number in 0..size.series {
        let episodes = if number == 0 {
            longest
        } else {
            left.div_ceil(size.series - number)
        };
        if number > 0 {
            left -= episodes;
        }
        make_series(&folder.join("Series"), number, episodes)?;
    }
    Ok(())
}

fn name(number: usize) -> String {
    let first = FIRST[number % FIRST.len()];
    let second = SECOND[(number / FIRST.len()) % SECOND.len()];
    let third = number / (FIRST.len() * SECOND.len());
    if third == 0 {
        format!("{first} {second}")
    } else {
        format!("{first} {second} of {}", FIRST[third % FIRST.len()])
    }
}

/// Makes one movie or a set of three, at most `most` movies, and says how many.
fn make_movie(movies: &Path, number: usize, most: usize) -> io::Result<usize> {
    let name = name(number);
    let dots = name.replace(' ', ".");
    let year = 1960 + number % 65;

    match number % 5 {
        0 => touch(&movies.join(format!("{name} ({year}).mkv"))),
        1 => touch(&movies.join(format!("{dots}.{year}.1080p.BluRay.x264-MADEUP.mp4"))),
        2 => {
            let folder = movies.join(format!("{name} ({year}) [1080p]"));
            touch(&folder.join(format!("{dots}.{year}.1080p.BluRay.x264-MADEUP.mp4")))?;
            touch(&folder.join(format!("{dots}.{year}.srt")))?;
            touch(&folder.join("poster.jpg"))
        }
        3 => {
            let folder = movies.join(format!("{dots}.{year}.720p.WEB-DL"));
            touch(&folder.join(format!("{dots}.{year}.720p.WEB-DL.mkv")))?;
            touch(&folder.join("Subs/English.srt"))?;
            touch(&folder.join("Subs/Arabic.srt"))?;
            touch(&folder.join("read me.txt"))
        }
        _ => {
            let folder = movies.join(format!("{name} Collection"));
            let parts = most.min(3);
            for part in 1..=parts {
                let year = year + part;
                touch(&folder.join(format!("{name} {part} ({year}).mkv")))?;
                touch(&folder.join(format!("{name} {part} ({year}).srt")))?;
            }
            return Ok(parts);
        }
    }?;
    Ok(1)
}

fn make_series(series: &Path, number: usize, episodes: usize) -> io::Result<()> {
    let name = name(number * 3 + 1);
    let dots = name.replace(' ', ".");
    let in_a_season = if number == 0 {
        episodes
    } else {
        LONGEST_SEASON
    };

    for index in 0..episodes {
        let (season, episode) = (1 + index / in_a_season, 1 + index % in_a_season);
        let code = format!("S{season:02}E{episode:02}");
        let path = match number % 3 {
            0 => format!("{name}/Season {season}/{name} - {code}.mkv"),
            1 => format!("{dots}/{dots}.S{season:02}.1080p.WEB-DL/{dots}.{code}.1080p.WEB-DL.mkv"),
            _ => format!("{name}/S{season}/{code}/{season}x{episode:02} {name}.mp4"),
        };
        let path = series.join(path);
        touch(&path)?;
        touch(&path.with_extension("srt"))?;
    }
    Ok(())
}

fn touch(path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    File::create(path).map(drop)
}
