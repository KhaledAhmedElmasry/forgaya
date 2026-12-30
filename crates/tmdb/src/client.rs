use std::fmt;
use std::ops::RangeInclusive;
use std::time::Duration;

use forgaya_actions::{
    CatalogError, PictureKind, SearchHit, SeriesDetails, TitleCatalog, TitleDetails,
};
use forgaya_core::{Collection, GuideEpisode, TitleKind, is_poster_name};
use serde::de::DeserializeOwned;
use ureq::http::{Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::TmdbKey;
use crate::answers::{CollectionAnswer, SearchAnswer, SeriesAnswer, TitleAnswer};
use crate::pace::Pace;

/// TMDB allows about 40 questions in a second. This is well below that.
const GAP: Duration = Duration::from_millis(40);
const TIMEOUT: Duration = Duration::from_secs(20);
/// How long one question waits in all when TMDB is busy. If TMDB asks for more,
/// the question is given up, and never asked too early.
const PATIENCE: Duration = Duration::from_secs(10);
/// TMDB adds no more than this to one answer.
const SEASONS_AT_ONCE: usize = 20;
/// Those that most series have.
const FIRST_SEASONS: RangeInclusive<u16> = 1..=20;
const MEGABYTE: u64 = 1024 * 1024;
const LARGEST_ANSWER: u64 = 10 * MEGABYTE;
/// Seasons are long, because everyone who worked on an episode is named in them.
const LARGEST_SERIES: u64 = 60 * MEGABYTE;

/// Where TMDB is. Tests put their own small server here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addresses {
    pub answers: String,
    pub pictures: String,
}

impl Default for Addresses {
    fn default() -> Self {
        Self {
            answers: "https://api.themoviedb.org/3".to_owned(),
            pictures: "https://image.tmdb.org/t/p".to_owned(),
        }
    }
}

/// TMDB, asked with the key of the viewer.
pub struct Tmdb {
    key: TmdbKey,
    addresses: Addresses,
    agent: Agent,
    pace: Pace,
}

impl Tmdb {
    #[must_use]
    pub fn new(key: TmdbKey, addresses: Addresses) -> Self {
        // The certificates of Windows itself, which it keeps up to date.
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .https_only(addresses.answers.starts_with("https:"))
            .user_agent(concat!("Forgaya/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();

        Self {
            key,
            addresses,
            agent,
            pace: Pace::new(GAP),
        }
    }

    /// Asks TMDB whether it accepts the key.
    pub fn check_key(&self) -> Result<(), CatalogError> {
        self.ask("authentication", &[]).map(drop)
    }

    fn read<T: DeserializeOwned>(
        &self,
        path: &str,
        words: &[(&str, &str)],
        largest: u64,
    ) -> Result<T, CatalogError> {
        self.ask(path, words)?
            .body_mut()
            .with_config()
            .limit(largest)
            .read_json()
            .map_err(|error| problem_of(&error))
    }

    fn ask(&self, path: &str, words: &[(&str, &str)]) -> Result<Response<Body>, CatalogError> {
        let mut patience = PATIENCE;
        loop {
            self.pace.wait();
            let address = format!("{}/{path}", self.addresses.answers);
            let mut question = self.agent.get(address).query_pairs(words.iter().copied());
            question = if self.key.is_token() {
                question.header("Authorization", format!("Bearer {}", self.key.as_str()))
            } else {
                question.query("api_key", self.key.as_str())
            };

            let answer = question.call().map_err(|error| problem_of(&error))?;
            if answer.status() != StatusCode::TOO_MANY_REQUESTS {
                return accepted(answer);
            }
            let pause = pause_of(&answer);
            patience = patience
                .checked_sub(pause)
                .ok_or(CatalogError::Unreachable)?;
            self.pace.pause(pause);
        }
    }
}

impl Tmdb {
    /// A series with all episodes of up to 20 seasons, in one question.
    fn some_seasons(&self, id: u32, seasons: &[u16]) -> Result<SeriesAnswer, CatalogError> {
        let added: Vec<_> = seasons.iter().map(|n| format!("season/{n}")).collect();
        let added = added.join(",");
        let mut words = vec![("language", "en-US")];
        if !added.is_empty() {
            words.push(("append_to_response", &added));
        }

        self.read(&format!("tv/{id}"), &words, LARGEST_SERIES)
    }

    fn some_details(&self, id: u32, seasons: &[u16]) -> Result<SeriesDetails, CatalogError> {
        self.some_seasons(id, seasons)?
            .into_details()
            .ok_or_else(without_a_name)
    }
}

impl TitleCatalog for Tmdb {
    fn search(
        &self,
        kind: TitleKind,
        title: &str,
        year: Option<u16>,
    ) -> Result<Vec<SearchHit>, CatalogError> {
        let (path, name_of_year) = match kind {
            TitleKind::Movie => ("search/movie", "year"),
            TitleKind::Series => ("search/tv", "first_air_date_year"),
        };
        let year = year.map(|year| year.to_string());
        let mut words = vec![
            ("query", title),
            ("include_adult", "false"),
            ("language", "en-US"),
        ];
        words.extend(year.as_deref().map(|year| (name_of_year, year)));

        self.read::<SearchAnswer>(path, &words, LARGEST_ANSWER)
            .map(SearchAnswer::into_hits)
    }

    fn title(&self, kind: TitleKind, id: u32) -> Result<TitleDetails, CatalogError> {
        let path = match kind {
            TitleKind::Movie => format!("movie/{id}"),
            TitleKind::Series => format!("tv/{id}"),
        };
        let words = [
            ("language", "en-US"),
            ("append_to_response", "alternative_titles"),
        ];

        self.read::<TitleAnswer>(&path, &words, LARGEST_ANSWER)?
            .into_details()
            .ok_or_else(without_a_name)
    }

    fn collection(&self, id: u32) -> Result<Collection, CatalogError> {
        let path = format!("collection/{id}");
        self.read::<CollectionAnswer>(&path, &[("language", "en-US")], LARGEST_ANSWER)
            .map(Collection::from)
    }

    fn series(&self, id: u32, seasons: &[u16]) -> Result<SeriesDetails, CatalogError> {
        let (first, others) = seasons.split_at(seasons.len().min(SEASONS_AT_ONCE));
        let mut details = self.some_details(id, first)?;
        for seasons in others.chunks(SEASONS_AT_ONCE) {
            details
                .episodes
                .extend(self.some_details(id, seasons)?.episodes);
        }
        Ok(details)
    }

    /// Most series have fewer seasons than fit in one question, so the first one asks for
    /// that many without knowing how many there are.
    fn guide(&self, id: u32) -> Result<Vec<GuideEpisode>, CatalogError> {
        let answer = self.some_seasons(id, &FIRST_SEASONS.collect::<Vec<_>>())?;
        let others: Vec<_> = answer
            .seasons()
            .filter(|season| *season > *FIRST_SEASONS.end())
            .collect();

        let mut guide: Vec<_> = answer.into_guide().collect();
        for seasons in others.chunks(SEASONS_AT_ONCE) {
            guide.extend(self.some_seasons(id, seasons)?.into_guide());
        }
        Ok(guide)
    }

    fn picture(&self, kind: PictureKind, name: &str) -> Result<Vec<u8>, CatalogError> {
        if !is_poster_name(name) {
            return Err(CatalogError::Strange("the name of a picture".to_owned()));
        }

        let address = format!("{}/{}{name}", self.addresses.pictures, width_of(kind));
        let answer = self
            .agent
            .get(address)
            .call()
            .map_err(|error| problem_of(&error))?;
        accepted(answer)
            // Pictures need no key, so the key can not be what is wrong.
            .map_err(|problem| match problem {
                CatalogError::KeyRefused => CatalogError::Gone,
                other => other,
            })?
            .body_mut()
            .with_config()
            .limit(LARGEST_ANSWER)
            .read_to_vec()
            .map_err(|error| problem_of(&error))
    }
}

/// Wide enough for a sharp screen: about 60 KB for a poster, 20 KB for the picture
/// of an episode and 150 KB for a wide one. TMDB lists the widths it has for each.
fn width_of(kind: PictureKind) -> &'static str {
    match kind {
        PictureKind::Poster => "w500",
        PictureKind::Backdrop => "w1280",
        PictureKind::Still => "w300",
    }
}

fn without_a_name() -> CatalogError {
    CatalogError::Strange("a title without a name".to_owned())
}

/// The key stays out of this, and `TmdbKey` hides it once more.
impl fmt::Debug for Tmdb {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Tmdb")
            .field("addresses", &self.addresses)
            .finish_non_exhaustive()
    }
}

/// Only the kind of problem is told, because its words can hold the address, and
/// the address holds the key.
fn problem_of(error: &ureq::Error) -> CatalogError {
    match error {
        ureq::Error::Json(_) => CatalogError::Strange("not what was asked for".to_owned()),
        ureq::Error::BodyExceedsLimit(_) => CatalogError::Strange("much too long".to_owned()),
        _ => CatalogError::Unreachable,
    }
}

fn accepted(answer: Response<Body>) -> Result<Response<Body>, CatalogError> {
    match answer.status().as_u16() {
        200..=299 => Ok(answer),
        401 | 403 => Err(CatalogError::KeyRefused),
        404 => Err(CatalogError::Gone),
        429 | 502..=504 => Err(CatalogError::Unreachable),
        other => Err(CatalogError::Strange(format!("status {other}"))),
    }
}

/// How long TMDB asks to wait, or a second if it does not say.
fn pause_of(answer: &Response<Body>) -> Duration {
    let seconds = answer
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok()?.parse().ok())
        .unwrap_or(1);
    Duration::from_secs(seconds).max(Duration::from_secs(1))
}
