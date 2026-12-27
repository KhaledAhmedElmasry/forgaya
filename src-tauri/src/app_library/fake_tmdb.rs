use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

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
}

impl FakeTmdb {
    pub fn start(answers: Vec<(&'static str, Value)>) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Shared {
            answers,
            asked: Mutex::default(),
            refuses: AtomicBool::new(false),
        });

        let server = Arc::clone(&shared);
        thread::spawn(move || {
            for stream in listener.incoming() {
                server.serve(&stream.unwrap());
            }
        });

        Self { address, shared }
    }

    /// Accepts no key from now on.
    pub fn refusing(self) -> Self {
        self.shared.refuses.store(true, Ordering::SeqCst);
        self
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
        self.asked.lock().unwrap().push(address);

        write!(
            stream,
            "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    }
}
