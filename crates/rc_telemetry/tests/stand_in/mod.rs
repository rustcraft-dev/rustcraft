//! A stand-in for the hub, for the tests of the crate and of its processes.

use std::io::{Read, Write};
use std::net::TcpListener;

/// What the hub answers to an installation that registers.
pub const REGISTERED: &str = r#"{"id":"00000000-0000-0000-0000-000000000007","key":"k"}"#;

/// Answers each request (its head in lower case, its body) with the status and the body that
/// `answer` gives, and returns the address.
pub fn serve(answer: impl Fn(&str, &[u8]) -> (u16, &'static str) + Send + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut bytes = Vec::new();
            let mut part = [0; 65536];
            let (head, length) = loop {
                let read = stream.read(&mut part).unwrap_or(0);
                bytes.extend_from_slice(&part[..read]);
                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .map_or(0, |n| n.trim().parse::<usize>().unwrap());
                    bytes.drain(..end + 4);
                    break (head, length);
                }
                if read == 0 {
                    break (String::new(), 0);
                }
            };
            while bytes.len() < length {
                let read = stream.read(&mut part).unwrap_or(0);
                if read == 0 {
                    break;
                }
                bytes.extend_from_slice(&part[..read]);
            }
            let (code, body) = answer(&head, &bytes);
            let _ = write!(
                stream,
                "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    url
}
