use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use serde_json::Value;

/// A web server on this computer that stands in for TMDB. It gives the answer of
/// the first address that the question starts with.
pub struct FakeTmdb {
    pub address: String,
    shared: Arc<Shared>,
}

struct Shared {
    answers: Vec<(&'static str, Value)>,
    asked: Mutex<Vec<String>>,
    refuses: AtomicBool,
    /// Questions that start like this get no answer yet.
    held: Mutex<Option<&'static str>>,
    released: Condvar,
}

impl FakeTmdb {
    pub fn start(answers: Vec<(&'static str, Value)>) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Shared {
            answers,
            asked: Mutex::default(),
            refuses: AtomicBool::new(false),
            held: Mutex::default(),
            released: Condvar::new(),
        });

        let server = Arc::clone(&shared);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let server = Arc::clone(&server);
                thread::spawn(move || server.serve(&stream.unwrap()));
            }
        });

        Self { address, shared }
    }

    /// Accepts no key from now on.
    pub fn refusing(self) -> Self {
        self.shared.refuses.store(true, Ordering::SeqCst);
        self
    }

    /// Leaves these questions without an answer until `release`.
    pub fn hold(&self, start: &'static str) {
        *self.shared.held.lock().unwrap() = Some(start);
    }

    pub fn release(&self) {
        *self.shared.held.lock().unwrap() = None;
        self.shared.released.notify_all();
    }

    /// Waits until such a question has come in.
    pub fn wait_for(&self, start: &str) {
        while !self.asked().iter().any(|asked| asked.starts_with(start)) {
            thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn asked(&self) -> Vec<String> {
        self.shared.asked.lock().unwrap().clone()
    }
}

impl Shared {
    fn serve(&self, mut stream: &TcpStream) {
        let mut lines = BufReader::new(stream).lines().map(Result::unwrap);
        let question = lines.next().unwrap();
        lines.find(String::is_empty);
        let address = question.split(' ').nth(1).unwrap().to_owned();

        let answer = self
            .answers
            .iter()
            .find(|(start, _)| address.starts_with(start))
            .map(|(_, body)| body.to_string());
        let (status, body) = match answer {
            _ if self.refuses.load(Ordering::SeqCst) => (401, String::new()),
            Some(body) => (200, body),
            None => (404, String::new()),
        };
        self.asked.lock().unwrap().push(address.clone());
        let held = self.held.lock().unwrap();
        let is_held =
            |held: &mut Option<&str>| held.is_some_and(|start| address.starts_with(start));
        drop(self.released.wait_while(held, is_held).unwrap());

        write!(
            stream,
            "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        // It fails when the app no longer waits for this answer.
        .unwrap_or_default();
    }
}
