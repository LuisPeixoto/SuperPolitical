//! Other words for what an adviser says (ARQ-09, IA-02, IA-04): from a model that runs on this computer, when the player asks for it. The game never
//! needs it. Only this computer is called, nothing is downloaded, and no key is kept: whoever uses an outside service runs its gateway here.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::time::Duration;

use sp_session::words;

/// The largest answer that is read.
const LARGEST: u64 = 256 * 1024;

/// The address of a server of this computer. Any other one is refused.
fn address(text: &str) -> Result<SocketAddr, String> {
    let text = text.trim().replacen("localhost", "127.0.0.1", 1);
    let address: SocketAddr = text.parse().map_err(|_| "The address has to be like 127.0.0.1:11434.".to_owned())?;
    let here = match address.ip() {
        IpAddr::V4(ip) => ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_loopback(),
    };
    if here { Ok(address) } else { Err("Only this computer can be used.".into()) }
}

/// The body of an answer of a server, whole or in pieces.
fn body(answer: &[u8]) -> Option<Vec<u8>> {
    let split = answer.windows(4).position(|four| four == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&answer[..split]).ok()?.to_ascii_lowercase();
    if !head.lines().next()?.contains(" 200") {
        return None;
    }
    let mut rest = &answer[split + 4..];
    if !head.contains("transfer-encoding: chunked") {
        return Some(rest.to_vec());
    }
    let mut whole = Vec::new();
    loop {
        let end = rest.windows(2).position(|two| two == b"\r\n")?;
        let size = usize::from_str_radix(std::str::from_utf8(&rest[..end]).ok()?.split(';').next()?.trim(), 16).ok()?;
        if size == 0 {
            return Some(whole);
        }
        whole.extend_from_slice(rest.get(end + 2..end + 2 + size)?);
        rest = rest.get(end + 4 + size..)?;
    }
}

/// Asks for other words. None is an answer that cannot be shown: the text of the game stays.
pub fn rewrite(at: &str, model: &str, said: &str, facts: &[String], language: &str) -> Result<Option<String>, String> {
    let address = address(at)?;
    if model.trim().is_empty() || model.len() > 120 || said.len() > 4_000 || facts.len() > 40 {
        return Err("The request is not right.".into());
    }
    let asked = words::request(model.trim(), said, facts, language).to_string();
    let far = |why: std::io::Error| format!("The model did not answer: {why}.");
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(2)).map_err(far)?;
    stream.set_read_timeout(Some(Duration::from_secs(40))).map_err(far)?;
    stream.set_write_timeout(Some(Duration::from_secs(5))).map_err(far)?;
    let head = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        asked.len()
    );
    stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(asked.as_bytes())).map_err(far)?;
    let mut answer = Vec::new();
    stream.take(LARGEST).read_to_end(&mut answer).map_err(far)?;
    let told: Option<serde_json::Value> = body(&answer).and_then(|body| serde_json::from_slice(&body).ok());
    let mut allowed = facts.to_vec();
    allowed.push(said.to_owned());
    Ok(told.as_ref().and_then(words::reply).and_then(|text| words::checked(text, &allowed)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// A server that answers once with what it is told, and gives back what it heard.
    fn serve(answer: String) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let heard = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut heard = Vec::new();
            let mut piece = [0; 4096];
            loop {
                let size = stream.read(&mut piece).unwrap();
                heard.extend_from_slice(&piece[..size]);
                let text = String::from_utf8_lossy(&heard).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head.lines().find_map(|line| line.strip_prefix("Content-Length: ")).unwrap();
                    if body.len() >= length.parse::<usize>().unwrap() {
                        break;
                    }
                }
            }
            stream.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(heard).unwrap()
        });
        (address, heard)
    }

    fn told(content: &str) -> String {
        let body = serde_json::json!({ "choices": [{ "message": { "content": content } }] }).to_string();
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len())
    }

    #[test]
    fn only_this_computer_is_called() {
        for outside in ["93.184.216.34:80", "example.com:80", "192.168.0.10:11434", "0.0.0.0:80", ""] {
            assert!(address(outside).is_err(), "{outside}");
        }
        assert!(address("localhost:11434").is_ok() && address("[::1]:8080").is_ok());
    }

    #[test]
    fn good_words_are_shown_and_invented_numbers_are_not() {
        let facts = ["Inflação: 4,2%".to_owned()];
        let (at, heard) = serve(told("Os preços sobem 4,2%, sem susto."));
        let said = rewrite(&at, "m", "A inflação está em 4,2%.", &facts, "Portuguese").unwrap();
        assert_eq!(said.as_deref(), Some("Os preços sobem 4,2%, sem susto."));
        assert!(heard.join().unwrap().starts_with("POST /v1/chat/completions"));
        let (at, _) = serve(told("Vai a 12%."));
        assert_eq!(rewrite(&at, "m", "A inflação está em 4,2%.", &facts, "Portuguese"), Ok(None));
    }

    #[test]
    fn a_server_that_answers_anything_changes_nothing() {
        for odd in ["HTTP/1.1 500 No\r\n\r\n{}", "HTTP/1.1 200 OK\r\n\r\nnot json", "nothing at all"] {
            let (at, _) = serve(odd.to_owned());
            assert_eq!(rewrite(&at, "m", "ok", &[], "English"), Ok(None), "{odd}");
        }
        assert!(rewrite("127.0.0.1:1", "m", "ok", &[], "English").is_err());
    }

    #[test]
    fn an_answer_in_pieces_is_put_together() {
        let answer = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n";
        assert_eq!(body(answer).unwrap(), b"abcde");
    }
}
