use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// What the small server answers to one question: a status, headers and a body.
#[derive(Clone)]
pub struct Answer {
    pub status: u16,
    pub headers: &'static str,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn json(body: &str) -> Self {
        Self {
            status: 200,
            headers: "Content-Type: application/json;charset=utf-8\r\n",
            body: body.into(),
        }
    }

    pub fn status(status: u16) -> Self {
        Self {
            status,
            headers: "",
            body: br#"{"success":false,"status_code":7,"status_message":"No."}"#.to_vec(),
        }
    }
}

/// A web server on this computer that stands in for TMDB. It gives its answers in
/// order, the last one again and again, and writes down what it was asked.
pub struct Server {
    pub address: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Server {
    pub fn with(answers: Vec<Answer>) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));

        let log = Arc::clone(&asked);
        thread::spawn(move || {
            for (number, stream) in listener.incoming().enumerate() {
                let answer = answers.get(number).or(answers.last()).unwrap();
                log.lock().unwrap().push(serve(&stream.unwrap(), answer));
            }
        });

        Self { address, asked }
    }

    /// Every question as its first line and its `Authorization`, if it had one.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

fn serve(mut stream: &TcpStream, answer: &Answer) -> String {
    let mut lines = BufReader::new(stream).lines().map(Result::unwrap);
    let mut question = lines.next().unwrap().replace(" HTTP/1.1", "");
    for line in lines.take_while(|line| !line.is_empty()) {
        if line.to_lowercase().starts_with("authorization") {
            question = format!("{question} | {}", line.split_once(": ").unwrap().1);
        }
    }

    let head = format!(
        "HTTP/1.1 {} X\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n",
        answer.status,
        answer.headers,
        answer.body.len()
    );
    stream.write_all(head.as_bytes()).unwrap();
    // It fails when the answer is too long for who asked.
    stream.write_all(&answer.body).unwrap_or_default();
    question
}
