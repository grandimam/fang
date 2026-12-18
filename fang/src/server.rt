//! The server: a thread for each connection, and one request on each.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use fang_core::request::Parser;

use crate::app::App;
use crate::request::Request;
use crate::response::Response;
use crate::text;

/// The most bytes of head that Fang reads before it answers 431.
const HEAD_LIMIT: usize = 16 * 1024;
/// The largest body that Fang accepts, like Flask's `MAX_CONTENT_LENGTH`.
const BODY_LIMIT: usize = 16 * 1024 * 1024;
/// How long Fang waits for a client to send or take more.
const TIMEOUT_SECONDS: u64 = 10;

pub(crate) fn serve(app: App, address: &str) {
    let listener = match TcpListener::bind(address) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("fang: can't listen on {address}: {error}");
            std::process::exit(1);
        }
    };
    println!(" * Serving Fang app");
    println!(" * Running on http://{address}/ (Press CTRL+C to quit)");
    let app = Arc::new(app);
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(_) => continue,
        };
        let app = Arc::clone(&app);
        thread::spawn(move || answer(&app, stream));
    }
}

enum Failure {
    /// The client went away, so there is no one to answer.
    Closed,
    /// The request was bad, and gets this status.
    Status(u16),
}

fn answer(app: &App, mut stream: TcpStream) {
    let timeout = Some(Duration::from_secs(TIMEOUT_SECONDS));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let remote = match stream.peer_addr() {
        Ok(address) => address.ip().to_string(),
        Err(_) => String::new(),
    };
    let bytes = match read_request(&mut stream, remote.clone()) {
        Ok(mut request) => {
            let response = app.dispatch(&mut request);
            println!("{remote} \"{} {}\" {}", request.method(), request.path(), response.status);
            response.to_bytes(request.method() == "HEAD")
        }
        Err(Failure::Closed) => return,
        Err(Failure::Status(status)) => {
            println!("{remote} - {status}");
            Response::text(text::reason(status)).status(status).to_bytes(false)
        }
    };
    let _ = stream.write_all(&bytes);
    let _ = stream.flush();
}

fn read_request(stream: &mut TcpStream, remote: String) -> Result<Request, Failure> {
    let mut parser = Parser::new();
    let mut buffer = [0u8; 4096];
    let mut head_size = 0;
    let mut body = Vec::new();
    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) if head_size == 0 => return Err(Failure::Closed),
            Ok(0) => return Err(Failure::Status(400)),
            Ok(count) => count,
            Err(_) => return Err(Failure::Closed),
        };
        let chunk = &buffer[..count];
        let taken = parser.feed(chunk);
        head_size += taken;
        if parser.is_settled() {
            body.extend_from_slice(&chunk[taken..]);
            break;
        }
        if head_size > HEAD_LIMIT {
            return Err(Failure::Status(431));
        }
    }
    let head = match parser.finish() {
        Some(head) => head,
        None => return Err(Failure::Status(400)),
    };
    let length = head.body_length;
    if length > BODY_LIMIT {
        return Err(Failure::Status(413));
    }
    // Fang answers one request on each connection, so it ignores anything after this body.
    body.truncate(length);
    while body.len() < length {
        let count = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => return Err(Failure::Closed),
            Ok(count) => count,
        };
        let wanted = length - body.len();
        body.extend_from_slice(&buffer[..count.min(wanted)]);
    }
    match Request::from_head(head, body, remote) {
        Some(request) => Ok(request),
        None => Err(Failure::Status(400)),
    }
}
