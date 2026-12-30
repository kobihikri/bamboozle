//! A server on this machine for the acquisition suite: a listener on a
//! free port, and one connection answered with a reply written here.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::thread::{self, JoinHandle};

/// What ends a line of a reply.
const LINE_ENDS: &str = "\r\n";
/// What a page's address opens with, and what it ends with.
const PLAIN: &str = "http://";
const ROOT: char = '/';

/// A listener on a free port of this machine, the host it is reached at
/// and the page a vendor would publish there.
pub fn listening() -> (TcpListener, String, String) {
    let bound = TcpListener::bind((Ipv4Addr::LOCALHOST, u16::MIN));
    let listener = bound.unwrap_or_else(|error| panic!("no free port: {error}"));
    let port = listener
        .local_addr()
        .map(|at| at.port())
        .unwrap_or_default();
    let host = Ipv4Addr::LOCALHOST.to_string();
    let page = format!("{PLAIN}{host}:{port}{ROOT}");
    (listener, host, page)
}

/// One whole reply: its status line, any header lines, and a body sent
/// with its length.
pub fn reply(status: &str, headers: &[String], body: &str) -> String {
    let opens = format!("HTTP/1.1 {status}");
    let length = format!("Content-Length: {}", body.len());
    let closes = "Connection: close".to_string();
    let mut lines = vec![opens, length, closes];
    lines.extend(headers.iter().cloned());
    lines.extend([String::new(), body.to_string()]);
    lines.join(LINE_ENDS)
}

/// Answers the listener's next connection with a reply, and gives the
/// request line it saw.
pub fn serving(listener: TcpListener, reply: String) -> JoinHandle<String> {
    thread::spawn(move || {
        let stream = listener.incoming().flatten().next();
        stream
            .map(|stream| answered(stream, &reply))
            .unwrap_or_default()
    })
}

/// Reads one request to its blank line, sends the reply, and gives the
/// request line.
fn answered(stream: TcpStream, reply: &str) -> String {
    let mut reader = BufReader::new(stream);
    let mut lines = (&mut reader).lines().map_while(Result::ok);
    let request = lines.next().unwrap_or_default();
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    drop(reader.get_mut().write_all(reply.as_bytes()));
    request
}

/// The request line a serving site saw; nothing when nobody asked, which
/// a connection made here and closed lets the site find out.
pub fn seen(page: &str, serving: JoinHandle<String>) -> String {
    let at = page.trim_start_matches(PLAIN).trim_end_matches(ROOT);
    drop(TcpStream::connect(at));
    serving.join().unwrap_or_default()
}

/// Whether nobody has connected to a listener.
pub fn untouched(listener: &TcpListener) -> bool {
    let waits = listener.set_nonblocking(true).is_ok();
    waits && listener.accept().is_err()
}
