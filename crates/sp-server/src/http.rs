//! The little of HTTP that a shared world needs: one question in each connection, small, with a limit for everything a stranger can send.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// The largest question. A character is the longest one, and it has some hundreds of letters.
const LARGEST_BODY: usize = 64 * 1024;
const LARGEST_HEAD: u64 = 8 * 1024;
/// The largest answer that a player accepts: the places and the outlines of the whole world.
const LARGEST_ANSWER: u64 = 64 * 1024 * 1024;
/// Who does not send or read for this long is gone.
const PATIENCE: Duration = Duration::from_secs(10);

pub struct Question {
    pub path: String,
    /// The secret of who asks, when they have one.
    pub token: String,
    pub body: Vec<u8>,
}

/// Reads a question. None is somebody who does not speak this language, or who sends too much.
pub fn read(stream: &TcpStream) -> Option<Question> {
    stream.set_read_timeout(Some(PATIENCE)).ok()?;
    stream.set_write_timeout(Some(PATIENCE)).ok()?;
    let mut head = BufReader::new(stream.take(LARGEST_HEAD));
    let mut first = String::new();
    head.read_line(&mut first).ok()?;
    let (mut length, mut token) = (0, String::new());
    loop {
        let mut line = String::new();
        if head.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let Some((name, value)) = line.split_once(':') else { break };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.trim().parse().ok().filter(|&length| length <= LARGEST_BODY)?,
            "authorization" => token = value.trim().strip_prefix("Bearer ").unwrap_or_default().to_owned(),
            _ => {}
        }
    }
    let mut parts = first.split(' ');
    let ("POST", path) = (parts.next()?, parts.next()?) else { return None };
    // What the reader of the head already took is the beginning of the body.
    let mut body = head.buffer().get(..length.min(head.buffer().len())).unwrap_or_default().to_vec();
    let rest = length - body.len();
    let mut stream = stream;
    let start = body.len();
    body.resize(start + rest, 0);
    stream.read_exact(&mut body[start..]).ok()?;
    Some(Question { path: path.to_owned(), token, body })
}

pub fn answer(mut stream: &TcpStream, status: u16, body: &[u8]) {
    let head = format!("HTTP/1.1 {status} \r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body));
}

/// Asks a server. The answer has the status and the body.
pub fn ask(address: &str, path: &str, token: &str, body: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let far = |why: std::io::Error| format!("The world did not answer: {why}.");
    let clean = |text: &str| !text.contains(['\r', '\n', ' ']);
    if !clean(address) || !clean(path) || !clean(token) {
        return Err("This address is not right.".into());
    }
    let first = address.to_socket_addrs().map_err(far)?.next().ok_or("This address leads nowhere.")?;
    let mut stream = TcpStream::connect_timeout(&first, Duration::from_secs(5)).map_err(far)?;
    stream.set_read_timeout(Some(Duration::from_secs(30))).map_err(far)?;
    stream.set_write_timeout(Some(PATIENCE)).map_err(far)?;
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body)).map_err(far)?;
    let mut whole = Vec::new();
    stream.take(LARGEST_ANSWER).read_to_end(&mut whole).map_err(far)?;
    let split = whole.windows(4).position(|four| four == b"\r\n\r\n").ok_or("The world answered something else.")?;
    let head = String::from_utf8_lossy(&whole[..split]);
    let status =
        head.split(' ').nth(1).and_then(|code| code.parse().ok()).ok_or("The world answered something else.")?;
    Ok((status, whole.split_off(split + 4)))
}
