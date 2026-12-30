use std::collections::HashMap;
use std::fmt;
use std::io::ErrorKind;
use std::time::Duration;

use forgaya_actions::{
    Account, AccountError, Answer, Everything, News, Notices, Permission, SignIn, SignedIn, Switch,
    TitleNumber, TitleToSend, Which,
};
use forgaya_core::AccountTitle;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use ureq::http::Response;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::{Agent, Body};

use crate::answers::{
    Bad, CodesAnswer, EverythingAnswer, Good, ItemsAnswer, NoticesAnswer, SessionAnswer,
};
use crate::changes::changes;

/// Where TrackIt is.
pub const ADDRESS: &str = "https://track-itt.vercel.app";

const TIMEOUT: Duration = Duration::from_secs(20);
/// Enough for an account with a hundred thousand watched episodes.
const LARGEST_ANSWER: u64 = 20 * 1024 * 1024;
/// TrackIt’s words about a problem are shown to the viewer, so they are kept short.
const LONGEST_WORDS: usize = 200;
const COOKIE: &str = "wt_session";
const NOTICES: &str = "/api/notifications";

/// The website TrackIt.
pub struct TrackIt {
    address: String,
    agent: Agent,
}

/// What a call is about, because the same problem means something else for each.
#[derive(Clone, Copy, PartialEq, Eq)]
enum About {
    Browser,
    NewCodes,
    Sync,
}

impl TrackIt {
    /// `address` is [`ADDRESS`]. Tests put their own small server here.
    #[must_use]
    pub fn new(address: impl Into<String>) -> Self {
        let address = address.into();
        // The certificates of Windows itself, which it keeps up to date.
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .https_only(!address.starts_with("http:"))
            // The password and the sign-in go to TrackIt, wherever it would like to send
            // them on to.
            .max_redirects(0)
            .user_agent(concat!("Forgaya/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        Self { address, agent }
    }

    fn at(&self, path: &str) -> String {
        format!("{}{path}", self.address)
    }
}

impl Account for TrackIt {
    fn sign_in(&self, permission: &Permission) -> Result<SignedIn, AccountError> {
        let answer = self
            .agent
            .post(self.at("/api/auth/app/session"))
            .send_json(json!({
                "code": permission.code,
                "codeVerifier": permission.verifier,
                "redirectUri": permission.sent_to,
            }))
            .map_err(|error| problem_of(&error))?;
        let answer = accepted(answer, About::Browser)?;
        let sign_in = sign_in_of(&answer)
            .ok_or_else(|| AccountError::Strange("no sign-in came with it".to_owned()))?;
        let SessionAnswer { user } = data_of(answer)?;
        Ok(SignedIn {
            sign_in,
            email: user.email,
            number: user.id,
            is_verified: user.is_verified,
        })
    }

    fn new_codes(&self, sign_in: &SignIn, password: &str) -> Result<Vec<String>, AccountError> {
        let answer = self
            .agent
            .post(self.at("/api/auth/recovery-codes"))
            .header("Cookie", cookie_of(sign_in))
            .send_json(json!({ "password": password }))
            .map_err(|error| match error {
                // It never got there.
                ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => {
                    AccountError::Unreachable
                }
                ureq::Error::Io(error) if error.kind() == ErrorKind::ConnectionRefused => {
                    AccountError::Unreachable
                }
                _ => AccountError::MaybeDone,
            })?;
        let answer = accepted(answer, About::NewCodes).map_err(|problem| match problem {
            // TrackIt never says it, but nobody can promise that for it.
            AccountError::Refused(words) if !password.is_empty() && words.contains(password) => {
                AccountError::Refused(String::new())
            }
            problem => problem,
        })?;
        let codes: CodesAnswer = data_of(answer).map_err(|_| AccountError::MaybeDone)?;
        Ok(codes.recovery_codes)
    }

    fn sign_out(&self, sign_in: &SignIn) -> Result<(), AccountError> {
        let answer = self
            .agent
            .post(self.at("/api/auth/logout"))
            .header("Cookie", cookie_of(sign_in))
            .send_empty()
            .map_err(|error| problem_of(&error))?;
        accepted(answer, About::Sync).map(drop)
    }

    fn everything(&self, sign_in: &SignIn) -> Result<Answer<Everything>, AccountError> {
        let answer = self
            .agent
            .get(self.at("/api/sync"))
            .header("Cookie", cookie_of(sign_in))
            .call()
            .map_err(|error| problem_of(&error))?;
        let answer = accepted(answer, About::Sync)?;
        let renewed = sign_in_of(&answer).filter(|new| new != sign_in);
        let everything: EverythingAnswer = data_of(answer)?;
        Ok(Answer {
            renewed,
            switches: everything.switches(),
            value: everything.into(),
        })
    }

    fn send(
        &self,
        sign_in: &SignIn,
        titles: &[TitleToSend],
    ) -> Result<Answer<HashMap<TitleNumber, AccountTitle>>, AccountError> {
        let answer = self
            .agent
            .post(self.at("/api/sync"))
            .header("Cookie", cookie_of(sign_in))
            .send_json(changes(titles))
            .map_err(|error| problem_of(&error))?;
        let answer = accepted(answer, About::Sync)?;
        let renewed = sign_in_of(&answer).filter(|new| new != sign_in);
        let items: ItemsAnswer = data_of(answer)?;
        Ok(Answer {
            renewed,
            switches: items.switches(),
            value: items.into_titles(),
        })
    }
}

impl News for TrackIt {
    fn notices(&self, sign_in: &SignIn) -> Result<Notices, AccountError> {
        let answer = self
            .agent
            .get(self.at(NOTICES))
            .header("Cookie", cookie_of(sign_in))
            .call()
            .map_err(|error| problem_of(&error))?;
        let answer: NoticesAnswer = data_of(accepted(answer, About::Sync)?)?;
        Ok(answer.into())
    }

    /// TrackIt takes one at a time, or all.
    fn mark_read(&self, sign_in: &SignIn, which: &Which) -> Result<(), AccountError> {
        let bodies = match which {
            Which::All => vec![json!({})],
            Which::These(ids) => ids.iter().map(|id| json!({ "id": id })).collect(),
        };
        for body in bodies {
            let answer = self
                .agent
                .post(self.at(NOTICES))
                .header("Cookie", cookie_of(sign_in))
                .send_json(body)
                .map_err(|error| problem_of(&error))?;
            accepted(answer, About::Sync)?;
        }
        Ok(())
    }

    fn delete(&self, sign_in: &SignIn, which: &Which) -> Result<(), AccountError> {
        let body = match which {
            Which::All => json!({ "all": true }),
            Which::These(ids) => json!({ "ids": ids }),
        };
        let answer = self
            .agent
            .delete(self.at(NOTICES))
            .header("Cookie", cookie_of(sign_in))
            .force_send_body()
            .send_json(body)
            .map_err(|error| problem_of(&error))?;
        accepted(answer, About::Sync).map(drop)
    }

    fn switch(&self, sign_in: &SignIn, switch: &Switch) -> Result<Option<Switch>, AccountError> {
        let answer = self
            .agent
            .post(self.at("/api/sync"))
            .header("Cookie", cookie_of(sign_in))
            .send_json(json!({ "changes": [{
                "tmdbId": switch.series,
                "mediaType": "tv",
                // TrackIt knows the name already, but refuses a title without one.
                "title": switch.name.as_deref().unwrap_or("Series"),
                "notify": switch.is_on,
                "videos": [],
            }] }))
            .map_err(|error| problem_of(&error))?;
        let items: ItemsAnswer = data_of(accepted(answer, About::Sync)?)?;
        let mut switches = items.switches().into_iter();
        Ok(switches.find(|now| now.series == switch.series))
    }
}

/// The sign-in is not in it, because it is never kept here.
impl fmt::Debug for TrackIt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TrackIt")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

fn cookie_of(sign_in: &SignIn) -> String {
    format!("{COOKIE}={}", sign_in.as_str())
}

/// The sign-in that comes with an answer. An empty one only takes the old one away.
fn sign_in_of(answer: &Response<Body>) -> Option<SignIn> {
    let cookies = answer.headers().get_all("set-cookie").iter();
    cookies
        .filter_map(|cookie| cookie.to_str().ok())
        .filter_map(|cookie| cookie.split(';').next()?.split_once('='))
        .find(|(name, value)| name.trim() == COOKIE && !value.trim().is_empty())
        .map(|(_, value)| SignIn::new(value.trim().to_owned()))
}

fn data_of<T: DeserializeOwned>(mut answer: Response<Body>) -> Result<T, AccountError> {
    let good: Good<T> = answer
        .body_mut()
        .with_config()
        .limit(LARGEST_ANSWER)
        .read_json()
        .map_err(|error| problem_of(&error))?;
    Ok(good.data)
}

/// Only the kind of problem is told, because nobody knows what its words hold.
fn problem_of(error: &ureq::Error) -> AccountError {
    match error {
        ureq::Error::Json(_) => AccountError::Strange("not what was asked for".to_owned()),
        ureq::Error::BodyExceedsLimit(_) => AccountError::Strange("much too long".to_owned()),
        _ => AccountError::Unreachable,
    }
}

fn accepted(mut answer: Response<Body>, about: About) -> Result<Response<Body>, AccountError> {
    let status = answer.status().as_u16();
    if (200..=299).contains(&status) {
        return Ok(answer);
    }

    // A page that says no in the way of someone else, such as a hotel, has no code.
    let said = answer
        .body_mut()
        .with_config()
        .limit(LARGEST_ANSWER)
        .read_json::<Value>()
        .ok()
        .and_then(|body| serde_json::from_value::<Bad>(body).ok());
    let (code, words) = said.map_or_else(Default::default, |bad| {
        (bad.error.code, short(&bad.error.message))
    });

    Err(match (about, code.as_str(), status) {
        (About::NewCodes, "WRONG_PASSWORD", _) => AccountError::WrongPassword,
        (About::NewCodes, "VALIDATION_ERROR", _) => AccountError::Refused(words),
        (About::Browser, "FORBIDDEN", _) => AccountError::TooLate,
        (About::Browser | About::NewCodes, "RATE_LIMIT_EXCEEDED", _)
        | (About::Browser | About::NewCodes, _, 429) => AccountError::TooManyTries,
        (About::NewCodes | About::Sync, "UNAUTHORIZED", 401) => AccountError::Ended,
        (_, _, 404) => AccountError::NotReady,
        (About::NewCodes, ..) => AccountError::MaybeDone,
        (_, _, 429 | 502..=504) => AccountError::Unreachable,
        _ => AccountError::Strange(format!("status {status}")),
    })
}

fn short(words: &str) -> String {
    words
        .chars()
        .filter(|c| !c.is_control())
        .take(LONGEST_WORDS)
        .collect()
}
