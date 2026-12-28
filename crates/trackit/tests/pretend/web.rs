use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use serde_json::Value;

use super::Answer;

pub(super) struct Question {
    /// Such as `GET /api/sync`.
    pub(super) line: String,
    pub(super) sign_in: Option<String>,
    pub(super) body: Value,
}

/// It is `None` when who asked is gone already.
pub(super) fn read(stream: &TcpStream) -> Option<Question> {
    let mut reader = BufReader::new(stream);
    let mut next_line = || {
        let mut line = String::new();
        reader.read_line(&mut line).ok().filter(|read| *read > 0)?;
        Some(line.trim_end().to_owned())
    };
    let line = next_line()?.replace(" HTTP/1.1", "");
    let (mut sign_in, mut length) = (None, 0);
    while let Some((name, value)) = next_line()?.split_once(": ") {
        match name.to_lowercase().as_str() {
            "cookie" => sign_in = value.strip_prefix("wt_session=").map(str::to_owned),
            "content-length" => length = value.parse().ok()?,
            _ => {}
        }
    }

    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Question {
        line,
        sign_in,
        body: serde_json::from_slice(&body).unwrap_or_default(),
    })
}

pub(super) fn write(mut stream: &TcpStream, answer: &Answer) {
    let cookie = answer.cookie.as_ref().map_or_else(String::new, |cookie| {
        format!("Set-Cookie: wt_session={cookie}; Path=/; HttpOnly\r\n")
    });
    let body = answer.body.to_string();
    write!(
        stream,
        "HTTP/1.1 {} X\r\n{cookie}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        answer.status,
        body.len()
    )
    // It fails when nobody waits for this answer any more.
    .unwrap_or_default();
}
