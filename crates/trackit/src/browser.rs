//! Signing in with the browser of the viewer, as RFC 8252 describes it: the website asks for
//! the password, and only a code that works once comes back to this computer.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use forgaya_actions::Permission;
use sha2::{Digest as _, Sha256};

/// The path that the browser comes back to.
const BACK: &str = "/signed-in";
/// How often it looks for the browser, and whether the viewer still wants it.
const LOOK_EVERY: Duration = Duration::from_millis(100);
/// Browsers open connections early and then say nothing for a while.
const SPEAKS_WITHIN: Duration = Duration::from_millis(800);
const LONGEST_QUESTION: u64 = 8 * 1024;

/// One sign-in that is on its way. While it exists, the browser can come back to it.
pub struct Visit {
    listener: TcpListener,
    site: String,
    sent_to: String,
    /// Shows that an answer belongs to this visit.
    state: String,
    /// Only its fingerprint goes to the browser. The code is worth nothing without it.
    verifier: String,
}

/// How a visit ended.
pub enum Returned {
    Allowed(Permission, Browser),
    /// The viewer pressed “Not now” on the website.
    Refused,
    /// Nobody came back in time, or the viewer gave up here.
    Nobody,
}

impl Visit {
    /// `site` is the address of the website. Nothing outside this computer can reach the
    /// place that this opens.
    pub fn begin(site: &str) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        Ok(Self {
            listener,
            site: site.to_owned(),
            sent_to: format!("http://127.0.0.1:{port}{BACK}"),
            state: random_words()?,
            verifier: random_words()?,
        })
    }

    /// The page to open in the browser.
    #[must_use]
    pub fn page(&self) -> String {
        format!(
            "{}/connect?response_type=code&client_id=forgaya&redirect_uri={}&state={}\
             &code_challenge={}&code_challenge_method=S256",
            self.site,
            self.sent_to.replace(':', "%3A").replace('/', "%2F"),
            self.state,
            challenge_of(&self.verifier),
        )
    }

    /// Waits for the browser, for as long as `goes_on` says so and not after `end`.
    #[must_use]
    pub fn wait(self, end: Instant, goes_on: impl Fn() -> bool) -> Returned {
        while goes_on() && Instant::now() < end {
            let Ok((stream, _)) = self.listener.accept() else {
                thread::sleep(LOOK_EVERY);
                continue;
            };
            if let Some(returned) = self.read(stream) {
                return returned;
            }
        }
        Returned::Nobody
    }

    /// It is `None` for everything that is not the answer to this visit.
    fn read(&self, stream: TcpStream) -> Option<Returned> {
        let browser = Browser {
            stream,
            site: self.site.clone(),
        };
        let Some(query) = browser.query() else {
            browser.answer("404 Not Found", "");
            return None;
        };
        let value_of = |name: &str| {
            let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
            pairs.find(|(key, _)| *key == name).map(|(_, value)| value)
        };
        // Any page in the browser can open this address, but none knows the state.
        if value_of("state") != Some(self.state.as_str()) {
            browser.answer("400 Bad Request", "");
            return None;
        }
        match value_of("code") {
            Some(code) if is_plain(code) => Some(Returned::Allowed(
                Permission {
                    code: code.to_owned(),
                    verifier: self.verifier.clone(),
                    sent_to: self.sent_to.clone(),
                },
                browser,
            )),
            _ => {
                browser.show_end(false);
                Some(Returned::Refused)
            }
        }
    }
}

/// The browser that came back. It waits to hear how it went.
pub struct Browser {
    stream: TcpStream,
    site: String,
}

impl Browser {
    /// Opens the page of the website that says to go back to Forgaya.
    pub fn show_end(&self, worked: bool) {
        let problem = if worked { "" } else { "?problem=1" };
        let place = format!("Location: {}/connect/done{problem}\r\n", self.site);
        self.answer("303 See Other", &place);
    }

    /// What stands after the `?`, if it asks for the page that it was sent to.
    fn query(&self) -> Option<String> {
        self.stream.set_nonblocking(false).ok()?;
        self.stream.set_read_timeout(Some(SPEAKS_WITHIN)).ok()?;
        self.stream.set_write_timeout(Some(SPEAKS_WITHIN)).ok()?;
        let mut line = String::new();
        BufReader::new((&self.stream).take(LONGEST_QUESTION))
            .read_line(&mut line)
            .ok()?;
        let path = line.strip_prefix("GET ")?.split(' ').next()?;
        let (page, query) = path.split_once('?')?;
        (page == BACK).then(|| query.to_owned())
    }

    fn answer(&self, status: &str, more: &str) {
        // If the browser is gone, there is nobody to tell.
        let _ = write!(
            &self.stream,
            "HTTP/1.1 {status}\r\n{more}Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n",
        );
    }
}

/// A code has no signs in it that an address would have to hide.
fn is_plain(code: &str) -> bool {
    let is_fine = |c: char| c.is_ascii_alphanumeric() || "-._~".contains(c);
    !code.is_empty() && code.len() <= 512 && code.chars().all(is_fine)
}

/// 43 letters that nobody can guess.
fn random_words() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn challenge_of(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fingerprint_is_the_one_of_the_standard() {
        // The example in RFC 7636, appendix B.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

        let challenge = challenge_of(verifier);

        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
