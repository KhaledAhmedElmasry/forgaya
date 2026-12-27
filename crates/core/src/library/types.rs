/// Everything the viewer has, sorted by title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    pub movies: Vec<Movie>,
    pub series: Vec<Series>,
    /// Videos that no rule could place. The viewer is asked about these.
    pub unclear: Vec<Unclear>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movie {
    pub title: String,
    pub year: Option<u16>,
    /// The set this movie belongs to, when its folder holds several movies.
    pub collection: Option<String>,
    /// The same movie more than once, such as in 720p and in 1080p.
    pub versions: Vec<VideoFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Series {
    pub title: String,
    pub year: Option<u16>,
    pub seasons: Vec<Season>,
}

/// Season 0 holds the specials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Season {
    pub number: u16,
    pub episodes: Vec<Episode>,
    /// The zips this season is in, when it is there only as zips. Forgaya
    /// shows it with a note to unzip it, and never opens the zips itself.
    pub zips: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub first: u16,
    /// The same as `first`, unless one file holds several episodes.
    pub last: u16,
    pub versions: Vec<VideoFile>,
}

/// Paths are relative to the movies or series folder, with `/` between parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFile {
    pub path: String,
    pub size: u64,
    /// Milliseconds since 1970.
    pub modified: i64,
    pub subtitles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unclear {
    pub path: String,
    pub reason: UnclearReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnclearReason {
    /// The name holds no title.
    NoTitle,
    /// It sits beside a movie but has another name.
    BesideMovie,
    /// It sits in a series but its name gives no episode.
    NoEpisode,
    /// Its episode is known, but nothing says which season it is in.
    NoSeason,
    /// It is a copy of a disc, which is a folder of many files.
    Disc,
    /// It is a zip that is large enough to hold videos, and no season is in its name.
    Zipped,
}
