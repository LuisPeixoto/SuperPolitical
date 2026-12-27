//! Serves the built interface and the engine to a browser of this computer, to develop and to test the screens with the real world.
//!
//!     cargo run --release -p sp-server --example serve -- <folder of the interface> <folder of the games> [port]
//!
//! It is not part of the game. It listens only on this computer and answers only pages it served itself.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use sp_server::table::Table;
use sp_session::Session;

/// A page of another site cannot send this header without asking first, and nobody answers that it may.
const HEADER: &str = "x-superpolitical";

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [pages, games, port @ ..] = &arguments[..] else {
        panic!("say the folder of the interface and the folder of the games")
    };
    let port: u16 = port.first().map_or(1431, |port| port.parse().expect("the port is a number"));
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("the port is free");
    let session = Arc::new(Session::new(PathBuf::from(games)));
    let table = Arc::new(Table::new(PathBuf::from(games)));
    // Whoever started this program reads the address from its first line.
    println!("http://127.0.0.1:{}", listener.local_addr().expect("it listens").port());
    for stream in listener.incoming().flatten() {
        let (session, table, pages) = (session.clone(), table.clone(), PathBuf::from(pages));
        std::thread::spawn(move || answer(&stream, &session, &table, &pages));
    }
}

fn answer(stream: &TcpStream, session: &Arc<Session>, table: &Table, pages: &Path) -> Option<()> {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).ok()?;
    let (mut length, mut ours) = (0_usize, false);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.split_once(':') else { break };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.trim().parse().ok()?,
            HEADER => ours = true,
            _ => {}
        }
    }
    let mut parts = first.split(' ');
    let (method, path) = (parts.next()?, parts.next()?.split(['?', '#']).next()?);
    if method == "POST" {
        if !ours || length > 1 << 20 {
            return send(stream, 403, "text/plain", b"");
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).ok()?;
        let arguments = serde_json::from_slice(&body).ok()?;
        // What the shell of the game would do about shared worlds, and the questions to the engine, wherever it is.
        let answered = match path.strip_prefix("/engine/") {
            Some(name) => table.engine(session, name, arguments),
            None => table.wish(session, arguments).map(|told| told.to_string().into_bytes()),
        };
        return match answered {
            Ok(answer) => send(stream, 200, "application/octet-stream", &answer),
            Err(why) => send(stream, 400, "text/plain; charset=utf-8", why.as_bytes()),
        };
    }
    let file = Path::new(path.trim_start_matches('/'));
    if file.components().any(|part| !matches!(part, Component::Normal(_))) {
        return send(stream, 404, "text/plain", b"");
    }
    let file = if path == "/" { pages.join("index.html") } else { pages.join(file) };
    let kind = match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("jpg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    };
    match std::fs::read(file) {
        Ok(bytes) => send(stream, 200, kind, &bytes),
        Err(_) => send(stream, 404, "text/plain", b""),
    }
}

fn send(mut stream: &TcpStream, status: u16, kind: &str, body: &[u8]) -> Option<()> {
    let head = format!(
        "HTTP/1.1 {status} \r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(body).ok()
}
