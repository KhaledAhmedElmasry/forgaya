//! The way through the browser and back. The website and the browser are made up.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use forgaya_trackit::browser::{Returned, Visit};

const SITE: &str = "https://website.example";

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(20)
}

/// What the page was opened with.
fn value(page: &str, name: &str) -> String {
    let (_, query) = page.split_once('?').unwrap();
    let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    let (_, value) = pairs.find(|(key, _)| *key == name).unwrap();
    value.replace("%3A", ":").replace("%2F", "/")
}

/// Opens an address as a browser does, and gives the head of the answer.
fn open(address: &str) -> String {
    let (host, path) = address
        .strip_prefix("http://")
        .unwrap()
        .split_once('/')
        .unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    write!(stream, "GET /{path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

#[test]
fn the_page_has_all_that_the_website_needs_and_no_secret() {
    let visit = Visit::begin(SITE).unwrap();
    let page = visit.page();

    assert!(page.starts_with("https://website.example/connect?"));
    assert_eq!(value(&page, "response_type"), "code");
    assert_eq!(value(&page, "client_id"), "forgaya");
    assert_eq!(value(&page, "code_challenge_method"), "S256");
    assert_eq!(value(&page, "state").len(), 43);
    assert_eq!(value(&page, "code_challenge").len(), 43);
    let back = value(&page, "redirect_uri");
    assert!(back.starts_with("http://127.0.0.1:") && back.ends_with("/signed-in"));
    let other = Visit::begin(SITE).unwrap().page();
    assert_ne!(value(&page, "state"), value(&other, "state"));
}

#[test]
fn the_browser_brings_a_code_and_is_sent_to_the_last_page() {
    let visit = Visit::begin(SITE).unwrap();
    let page = visit.page();
    let back = value(&page, "redirect_uri");
    let address = format!("{back}?code=a-code.1&state={}", value(&page, "state"));
    let browser = thread::spawn(move || open(&address));

    let Returned::Allowed(permission, waiting) = visit.wait(soon(), || true) else {
        panic!("it did not come back");
    };

    assert_eq!(permission.code, "a-code.1");
    assert_eq!(permission.sent_to, back);
    assert_eq!(permission.verifier.len(), 43);
    assert!(!page.contains(&permission.verifier));
    waiting.show_end(true);
    drop(waiting);
    let answer = browser.join().unwrap();
    assert!(answer.starts_with("HTTP/1.1 303 "));
    assert!(answer.contains("\r\nLocation: https://website.example/connect/done\r\n"));
}

#[test]
fn what_does_not_belong_to_the_visit_is_passed_over() {
    let visit = Visit::begin(SITE).unwrap();
    let page = visit.page();
    let (back, state) = (value(&page, "redirect_uri"), value(&page, "state"));
    let strangers = thread::spawn(move || {
        // A browser can open a connection and say nothing.
        let host = back.strip_prefix("http://").unwrap();
        let _silent = TcpStream::connect(host.strip_suffix("/signed-in").unwrap()).unwrap();
        let guessed = open(&format!("{back}?code=stolen&state=guessed"));
        let elsewhere = open(&back.replace("signed-in", &format!("other?state={state}")));
        let good = open(&format!("{back}?state={state}&code=right"));
        (guessed, elsewhere, good)
    });

    let Returned::Allowed(permission, waiting) = visit.wait(soon(), || true) else {
        panic!("it did not come back");
    };
    assert_eq!(permission.code, "right");
    waiting.show_end(false);
    drop(waiting);

    let (guessed, elsewhere, good) = strangers.join().unwrap();
    assert!(guessed.starts_with("HTTP/1.1 400 "));
    assert!(elsewhere.starts_with("HTTP/1.1 404 "));
    assert!(good.contains("Location: https://website.example/connect/done?problem=1\r\n"));
}

#[test]
fn not_now_ends_the_visit() {
    let visit = Visit::begin(SITE).unwrap();
    let page = visit.page();
    let (back, state) = (value(&page, "redirect_uri"), value(&page, "state"));
    let address = format!("{back}?error=access_denied&state={state}");
    let browser = thread::spawn(move || open(&address));

    assert!(matches!(visit.wait(soon(), || true), Returned::Refused));
    assert!(browser.join().unwrap().contains("/connect/done?problem=1"));
}

#[test]
fn it_ends_when_the_viewer_gives_up_and_when_the_time_is_over() {
    let goes_on = AtomicBool::new(true);
    thread::scope(|scope| {
        let visit = Visit::begin(SITE).unwrap();
        let waiting = scope.spawn(|| visit.wait(soon(), || goes_on.load(Ordering::SeqCst)));
        thread::sleep(Duration::from_millis(50));
        goes_on.store(false, Ordering::SeqCst);
        assert!(matches!(waiting.join().unwrap(), Returned::Nobody));
    });

    let visit = Visit::begin(SITE).unwrap();
    let end = Instant::now() + Duration::from_millis(150);
    assert!(matches!(visit.wait(end, || true), Returned::Nobody));
}
