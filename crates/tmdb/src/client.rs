use std::fmt;
use std::time::Duration;

use forgaya_actions::{CatalogError, SearchHit, TitleCatalog, TitleDetails};
use forgaya_core::{Collection, TitleKind, is_poster_name};
use serde::de::DeserializeOwned;
use ureq::http::{Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::TmdbKey;
use crate::answers::{CollectionAnswer, SearchAnswer, TitleAnswer};
use crate::pace::Pace;

/// TMDB allows about 40 questions in a second. This is well below that.
const GAP: Duration = Duration::from_millis(40);
const TIMEOUT: Duration = Duration::from_secs(20);
/// How long one question waits in all when TMDB is busy. If TMDB asks for more,
/// the question is given up, and never asked too early.
const PATIENCE: Duration = Duration::from_secs(10);
/// Wide enough for a poster on a sharp screen, and about 30 KB.
const POSTER_WIDTH: &str = "w342";
const LARGEST_ANSWER: u64 = 10 * 1024 * 1024;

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
    ) -> Result<T, CatalogError> {
        self.ask(path, words)?
            .body_mut()
            .with_config()
            .limit(LARGEST_ANSWER)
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

        self.read::<SearchAnswer>(path, &words)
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

        self.read::<TitleAnswer>(&path, &words).and_then(|answer| {
            answer
                .into_details()
                .ok_or_else(|| CatalogError::Strange("a title without a name".to_owned()))
        })
    }

    fn collection(&self, id: u32) -> Result<Collection, CatalogError> {
        self.read::<CollectionAnswer>(&format!("collection/{id}"), &[("language", "en-US")])
            .map(Collection::from)
    }

    fn poster(&self, name: &str) -> Result<Vec<u8>, CatalogError> {
        if !is_poster_name(name) {
            return Err(CatalogError::Strange("the name of a poster".to_owned()));
        }

        let address = format!("{}/{POSTER_WIDTH}{name}", self.addresses.pictures);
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
