//! A pretend TrackIt on this computer. It keeps accounts, and does what `docs/trackit.md`
//! says, so whole stories can be played against it. The real one is never asked.

mod account;
mod rules;
mod web;

use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

pub use account::Title;
use account::{PretendAccount, PretendNotice};
use web::Question;

/// A title by its kind, `movie` or `tv`, and its number in TMDB.
pub type Number = (&'static str, u32);
/// The season and the episode, or `None` for a movie.
pub type Video = Option<(u16, u16)>;

#[derive(Clone)]
pub struct PretendTrackIt {
    pub address: String,
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    site: Mutex<Site>,
    released: Condvar,
}

/// What goes wrong with the next questions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Trouble {
    #[default]
    None,
    /// Its database can not be reached.
    Down,
    /// The calls for syncing are not live yet.
    NotReady,
    /// What was sent is saved, but the connection breaks before the answer.
    LosesAnswers,
    /// Nothing is answered until this changes.
    Hangs,
}

#[derive(Default)]
struct Site {
    now: i64,
    accounts: BTreeMap<String, PretendAccount>,
    /// What each code that the browser got is good for.
    allowed: BTreeMap<String, Allowed>,
    /// The email behind each sign-in.
    sign_ins: BTreeMap<String, String>,
    given: usize,
    trouble: Trouble,
    /// Its answers have no `addedAt`.
    is_older: bool,
    /// It does not know `remove` yet.
    can_not_remove: bool,
    /// It does not tell Forgaya of new episodes yet.
    can_not_notify: bool,
    asked: Vec<String>,
}

/// One time that a viewer let Forgaya in.
struct Allowed {
    email: String,
    sent_to: String,
}

struct Answer {
    status: u16,
    cookie: Option<String>,
    body: Value,
}

impl Answer {
    fn good(data: &Value) -> Self {
        Self {
            status: 200,
            cookie: None,
            body: json!({ "success": true, "data": data }),
        }
    }

    fn bad(status: u16, code: &str, message: &str) -> Self {
        Self {
            status,
            cookie: None,
            body: json!({ "success": false, "error": { "code": code, "message": message } }),
        }
    }
}

fn refusal(message: &str) -> Answer {
    Answer::bad(400, "VALIDATION_ERROR", message)
}

impl PretendTrackIt {
    pub fn start() -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Shared::default());

        let server = Arc::clone(&shared);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (server, stream) = (Arc::clone(&server), stream.unwrap());
                thread::spawn(move || {
                    if let Some(question) = web::read(&stream)
                        && let Some(answer) = server.answer(&question)
                    {
                        web::write(&stream, &answer);
                    }
                });
            }
        });
        Self { address, shared }
    }

    fn site(&self) -> MutexGuard<'_, Site> {
        self.shared.site.lock().unwrap()
    }

    /// The viewer lets Forgaya in on `page`, which it opened in the browser. Gives the
    /// address that the browser opens then.
    pub fn allow(&self, page: &str, email: &str) -> String {
        let (_, query) = page.split_once("/connect?").unwrap();
        let value_of = |name: &str| {
            let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
            let (_, value) = pairs.find(|(key, _)| *key == name).unwrap();
            value.replace("%3A", ":").replace("%2F", "/")
        };
        let sent_to = value_of("redirect_uri");
        let mut site = self.site();
        site.given += 1;
        let code = format!("allowed-{}", site.given);
        let back = format!("{sent_to}?code={code}&state={}", value_of("state"));
        let email = email.to_owned();
        site.allowed.insert(code, Allowed { email, sent_to });
        back
    }

    /// Sets the clock of the website, in seconds since 1970.
    pub fn set_time(&self, now: i64) {
        self.site().now = now;
    }

    pub fn add_account(&self, email: &str, password: &str) {
        let mut site = self.site();
        site.given += 1;
        let account = PretendAccount {
            number: format!("account-{}", site.given),
            ..PretendAccount::new(password)
        };
        site.accounts.insert(email.to_owned(), account);
    }

    /// As TrackIt does it with an account that was not confirmed for 7 days.
    pub fn delete_account(&self, email: &str) {
        self.site().accounts.remove(email);
        self.end_sign_ins();
    }

    pub fn be_in(&self, trouble: Trouble) {
        self.site().trouble = trouble;
        self.shared.released.notify_all();
    }

    pub fn does_not_say_when_titles_were_added(&self) {
        self.site().is_older = true;
    }

    pub fn can_not_remove(&self, can_not: bool) {
        self.site().can_not_remove = can_not;
    }

    pub fn can_not_notify(&self, can_not: bool) {
        self.site().can_not_notify = can_not;
    }

    /// The website finds that an episode came out. `made_at` is such as
    /// `2026-12-30T08:00:12.000Z`.
    pub fn new_episode(&self, email: &str, series: u32, episode: (u16, u16), made_at: &str) {
        let mut site = self.site();
        site.given += 1;
        let notice = PretendNotice {
            id: format!("notice-{}", site.given),
            series,
            episode,
            is_read: false,
            made_at: made_at.to_owned(),
        };
        site.account(email).notices.push(notice);
    }

    /// How many notices are there, and how many of them are unread.
    pub fn notices(&self, email: &str) -> (usize, usize) {
        let notices = &self.site().accounts[email].notices;
        let unread = notices.iter().filter(|notice| !notice.is_read).count();
        (notices.len(), unread)
    }

    /// Ends all sign-ins, as when the password was changed.
    pub fn end_sign_ins(&self) {
        self.site().sign_ins.clear();
    }

    pub fn sign_ins(&self) -> usize {
        self.site().sign_ins.len()
    }

    /// Every question so far, such as `GET /api/sync`.
    pub fn asked(&self) -> Vec<String> {
        self.site().asked.clone()
    }

    /// Waits until this was asked that often.
    pub fn wait_for(&self, question: &str, times: usize) {
        for _ in 0..1_000 {
            let asked = self.asked();
            if asked.iter().filter(|asked| *asked == question).count() >= times {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("{question} was not asked {times} times: {:?}", self.asked());
    }

    /// The recovery codes that open an account now.
    pub fn codes(&self, email: &str) -> Vec<String> {
        self.site().accounts[email].codes.clone()
    }

    pub fn title(&self, email: &str, number: Number) -> Option<Title> {
        self.site().accounts[email].titles.get(&number).cloned()
    }

    pub fn titles(&self, email: &str) -> BTreeMap<Number, Title> {
        self.site().accounts[email].titles.clone()
    }

    /// Somebody uses the website itself.
    pub fn on_the_website(&self, email: &str, number: Number, change: impl FnOnce(&mut Title)) {
        let mut site = self.site();
        let now = site.now;
        let titles = &mut site.account(email).titles;
        let before = titles.get(&number).cloned().unwrap_or_else(|| Title {
            added_at: now,
            ..Title::default()
        });
        let mut title = before.clone();
        change(&mut title);
        title.changed_at = now;
        titles.insert(number, title.after_ticking(&before));
    }

    pub fn remove_on_the_website(&self, email: &str, number: Number) {
        self.site().account(email).titles.remove(&number);
    }
}

impl Site {
    fn account(&mut self, email: &str) -> &mut PretendAccount {
        self.accounts.get_mut(email).unwrap()
    }

    fn new_sign_in(&mut self, email: &str) -> String {
        self.given += 1;
        let sign_in = format!("sign-in.{}", self.given);
        self.sign_ins.insert(sign_in.clone(), email.to_owned());
        sign_in
    }

    fn log_in(&mut self, email: &str, password: &str) -> Answer {
        let email = email.trim().to_lowercase();
        if !rules::is_email(&email) {
            return refusal("Please provide a valid email address");
        }
        if password.is_empty() {
            return refusal("Password is required");
        }
        match self.accounts.get(&email) {
            Some(account) if account.password == password => Answer {
                cookie: Some(self.new_sign_in(&email)),
                ..Answer::good(&json!({}))
            },
            _ => Answer::bad(401, "UNAUTHORIZED", "Invalid email or password"),
        }
    }

    /// A code works once.
    fn let_in(&mut self, code: &str, verifier: &str, sent_to: &str) -> Answer {
        let allowed = self.allowed.remove(code);
        let Some(allowed) = allowed.filter(|it| it.sent_to == sent_to && verifier.len() >= 43)
        else {
            return Answer::bad(403, "FORBIDDEN", "Start again.");
        };
        let account = self.account(&allowed.email);
        let user = json!({
            "id": account.number,
            "email": allowed.email,
            "isVerified": account.is_verified,
        });
        Answer {
            cookie: Some(self.new_sign_in(&allowed.email)),
            ..Answer::good(&json!({ "user": user }))
        }
    }

    fn sign_up(&mut self, email: &str, password: &str) -> Answer {
        let email = email.trim().to_lowercase();
        if !rules::is_email(&email) {
            return refusal("Please provide a valid email address");
        }
        if let Some(problem) = rules::problem_with_password(password) {
            return refusal(problem);
        }
        if self.accounts.contains_key(&email) {
            let taken = "An account with this email address already exists.";
            return Answer::bad(409, "CONFLICT", taken);
        }
        let codes = self.make_codes();
        let account = PretendAccount {
            is_verified: false,
            codes: codes.clone(),
            ..PretendAccount::new(password)
        };
        self.accounts.insert(email.clone(), account);
        Answer {
            status: 201,
            cookie: Some(self.new_sign_in(&email)),
            ..Answer::good(&json!({ "recoveryCodes": codes }))
        }
    }

    fn make_codes(&mut self) -> Vec<String> {
        self.given += 1;
        let round = self.given;
        (0..10)
            .map(|number| format!("code-{round}-{number}"))
            .collect()
    }

    fn new_codes(&mut self, sign_in: Option<&String>, password: &str) -> Answer {
        const MOST_TRIES: usize = 5;
        let email = sign_in.and_then(|sign_in| self.sign_ins.get(sign_in));
        let Some(email) = email.cloned() else {
            return Answer::bad(401, "UNAUTHORIZED", "Sign in first.");
        };
        if password.is_empty() {
            return refusal("Password is required");
        }
        let codes = self.make_codes();
        let account = self.account(&email);
        if account.wrong_passwords >= MOST_TRIES {
            return Answer::bad(429, "RATE_LIMIT_EXCEEDED", "Try again later.");
        }
        if account.password != password {
            account.wrong_passwords += 1;
            return Answer::bad(403, "WRONG_PASSWORD", "That password is not right.");
        }
        account.codes.clone_from(&codes);
        Answer::good(&json!({ "recoveryCodes": codes }))
    }

    fn sync(&mut self, question: &Question) -> Answer {
        if self.trouble == Trouble::NotReady {
            return Answer::bad(404, "NOT_FOUND", "No such page.");
        }
        let sign_in = question.sign_in.as_ref();
        let Some(email) = sign_in
            .and_then(|sign_in| self.sign_ins.get(sign_in))
            .cloned()
        else {
            return Answer::bad(401, "UNAUTHORIZED", "Sign in first.");
        };
        let (now, is_older, can_remove) = (self.now, self.is_older, !self.can_not_remove);
        let can_notify = !self.can_not_notify;
        let item = |title| {
            let mut item = Title::item(title);
            if is_older {
                item.as_object_mut().unwrap().remove("addedAt");
            }
            if !can_notify {
                item.as_object_mut().unwrap().remove("notify");
            }
            item
        };
        let account = self.account(&email);
        if question.line.starts_with("GET") {
            let items: Vec<_> = account.titles.iter().map(item).collect();
            let user = json!({ "email": email, "isVerified": account.is_verified });
            let mut everything = json!({ "user": user, "items": items });
            if can_remove {
                everything["canRemove"] = true.into();
            }
            if can_notify {
                everything["canNotify"] = true.into();
            }
            return Answer::good(&everything);
        }

        let Some(changes) = rules::changes_in(&question.body) else {
            return refusal("Something that was sent is not right");
        };
        let sent: BTreeSet<_> = changes
            .iter()
            .filter_map(|change| account.receive(change, now, can_remove))
            .collect();
        let items: Vec<_> = account
            .titles
            .iter()
            .filter(|(number, _)| sent.contains(number))
            .map(item)
            .collect();
        Answer::good(&json!({ "items": items }))
    }
}

impl Site {
    /// The list of new episodes.
    fn tell(&mut self, question: &Question) -> Answer {
        let sign_in = question.sign_in.as_ref();
        let email = sign_in.and_then(|sign_in| self.sign_ins.get(sign_in));
        let Some(email) = email.cloned() else {
            return Answer::bad(401, "UNAUTHORIZED", "Sign in first.");
        };
        let notices = &mut self.account(&email).notices;
        let body = &question.body;
        if question.line.starts_with("POST") {
            let id = body["id"].as_str();
            for notice in notices {
                notice.is_read |= id.is_none_or(|id| id == notice.id);
            }
            return Answer::good(&json!({}));
        }
        if question.line.starts_with("DELETE") {
            let ids = body["ids"].as_array().cloned().unwrap_or_default();
            notices.retain(|notice| body["all"] != true && !ids.contains(&json!(notice.id)));
            return Answer::good(&json!({}));
        }
        let newest = notices.iter().rev().take(50).map(|notice| {
            let (season, episode) = notice.episode;
            json!({
                "_id": notice.id,
                "type": "new_episode",
                "title": "New Episode: Northern Lights",
                "message": format!("Season {season}, Episode {episode} is now available."),
                "tmdbId": notice.series,
                "seasonNumber": season,
                "episodeNumber": episode,
                "episodeName": "Quiet Water",
                "read": notice.is_read,
                "createdAt": notice.made_at,
            })
        });
        Answer::good(&json!({
            "notifications": newest.collect::<Vec<_>>(),
            "unreadCount": notices.iter().filter(|notice| !notice.is_read).count(),
        }))
    }
}

impl Shared {
    /// The answer is `None` when the connection breaks.
    fn answer(&self, question: &Question) -> Option<Answer> {
        let mut site = self.site.lock().unwrap();
        site.asked.push(question.line.clone());
        let hangs = |site: &mut Site| site.trouble == Trouble::Hangs;
        let mut site = self.released.wait_while(site, hangs).unwrap();
        if site.trouble == Trouble::Down {
            return Some(Answer::bad(503, "SERVICE_UNAVAILABLE", "Try again later."));
        }

        let word = |name: &str| question.body[name].as_str().unwrap_or_default().to_owned();
        let answer = match question.line.as_str() {
            "POST /api/auth/login" => site.log_in(&word("email"), &word("password")),
            "POST /api/auth/signup" => site.sign_up(&word("email"), &word("password")),
            "POST /api/auth/app/session" if site.trouble != Trouble::NotReady => {
                site.let_in(&word("code"), &word("codeVerifier"), &word("redirectUri"))
            }
            "POST /api/auth/logout" => {
                site.sign_ins
                    .retain(|sign_in, _| Some(sign_in) != question.sign_in.as_ref());
                Answer::good(&json!({}))
            }
            "POST /api/auth/recovery-codes" if site.trouble != Trouble::NotReady => {
                site.new_codes(question.sign_in.as_ref(), &word("password"))
            }
            "GET /api/sync" | "POST /api/sync" => site.sync(question),
            "GET /api/notifications" | "POST /api/notifications" | "DELETE /api/notifications"
                if !site.can_not_notify =>
            {
                site.tell(question)
            }
            _ => Answer::bad(404, "NOT_FOUND", "No such page."),
        };
        let changes_something = ["POST /api/sync", "POST /api/auth/recovery-codes"];
        let is_lost = site.trouble == Trouble::LosesAnswers
            && changes_something.contains(&question.line.as_str());
        (!is_lost).then_some(answer)
    }
}
