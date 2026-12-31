//! A vendor's site is one source of a catalogue: its index and its presets
//! fetched by address, with a path's spaces and marks encoded, a missing
//! file refused by name, an oversized file refused, and a silent server
//! given up on.

use bamboozle_catalogue::SiteCatalogue;
use bamboozle_preset::CatalogueSource;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[path = "site_catalogue/carried.rs"]
mod carried;

const LOCAL: &str = "127.0.0.1:0";
const INDEX: &str = r#"{"presets":[]}"#;
const PRESET: &str = r#"{"name":"Maker PLA+ @BBL H2C"}"#;
const PRESET_PATH: &str = "preset/Maker PLA+/Maker PLA+ @BBL H2C.json";
const FOUND: &str = "200 OK";
const MISSING: &str = "404 Not Found";
/// A limit the preset's body is longer than.
const SMALL: u64 = 8;
const SHORT_WAIT: Duration = Duration::from_millis(300);
/// Longer than giving up may take, and far shorter than the usual patience.
const SOON: Duration = Duration::from_secs(5);

/// A listener on a free local port and the address a catalogue reaches it at.
fn listening() -> (Option<TcpListener>, String) {
    let listener = TcpListener::bind(LOCAL).ok();
    let address = listener.as_ref().and_then(|bound| bound.local_addr().ok());
    let base = address.map(|at| format!("http://{at}"));
    (listener, base.unwrap_or_default())
}

/// Answers one connection for each answer given, in turn, and gives the
/// request lines it saw.
fn serving(answers: &[(&str, &str)]) -> (String, JoinHandle<Vec<String>>) {
    let (listener, base) = listening();
    let replies: Vec<String> = answers.iter().map(reply).collect();
    let seen = thread::spawn(move || {
        let streams = listener.iter().flat_map(TcpListener::incoming).flatten();
        let turns = replies.into_iter().zip(streams);
        let answered = turns.map(|(reply, stream)| answered(stream, &reply));
        answered.collect()
    });
    (base, seen)
}

/// One whole response: a status, and a body sent with its length.
fn reply((status, body): &(&str, &str)) -> String {
    let length = body.len();
    format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}")
}

/// Reads one request to its blank line, sends the reply, and gives the request line.
fn answered(stream: TcpStream, reply: &str) -> String {
    let mut reader = BufReader::new(stream);
    let mut lines = (&mut reader).lines().map_while(Result::ok);
    let request = lines.next().unwrap_or_default();
    lines.take_while(|line| !line.is_empty()).for_each(drop);
    let sent = reader.get_mut().write_all(reply.as_bytes());
    assert!(sent.is_ok(), "the reply is sent: {sent:?}");
    request
}

// contract: SRC-4
#[test]
fn site_catalogue_fetches_the_index_and_an_encoded_preset_path() {
    let (base, seen) = serving(&[(FOUND, INDEX), (FOUND, PRESET)]);
    let source = SiteCatalogue::at(&base);

    let read = [source.index(), source.preset(PRESET_PATH)];

    let expected = [INDEX, PRESET].map(|text| Ok(text.as_bytes().to_vec()));
    assert_eq!(
        read, expected,
        "the index and the preset as the site serves them"
    );
    let asked = seen.join().unwrap_or_default();
    let lines = [
        "GET /index.json HTTP/1.1",
        "GET /preset/Maker%20PLA%2B/Maker%20PLA%2B%20%40BBL%20H2C.json HTTP/1.1",
    ];
    assert_eq!(
        asked, lines,
        "each file asked for once, its path encoded but for the slashes"
    );
}

// contract: SRC-5
#[test]
fn site_catalogue_refuses_a_missing_file_by_its_path() {
    let (base, _seen) = serving(&[(MISSING, MISSING)]);

    let read = SiteCatalogue::at(&base).preset(PRESET_PATH);

    let said = read.map_err(|refusal| refusal.to_string());
    let named = said.as_ref().is_err_and(|said| said.contains(PRESET_PATH));
    assert!(
        named,
        "a file the site lacks is refused by its path: {said:?}"
    );
}

// contract: SRC-6
#[test]
fn site_catalogue_refuses_a_file_past_its_limit() {
    let (base, _seen) = serving(&[(FOUND, PRESET), (FOUND, PRESET)]);
    let source = SiteCatalogue::at(&base);

    let read = [
        source.preset(PRESET_PATH).is_ok(),
        source.limited_to(SMALL).preset(PRESET_PATH).is_ok(),
    ];

    assert_eq!(
        read,
        [true, false],
        "taken within the limit, refused past it"
    );
}

// contract: SRC-7
#[test]
fn site_catalogue_gives_up_on_a_silent_server() {
    let (listener, base) = listening();
    let began = Instant::now();

    let read = SiteCatalogue::at(&base).within(SHORT_WAIT).index();

    assert!(began.elapsed() < SOON, "it gives up within its patience");
    assert!(
        listener.is_some() && read.is_err(),
        "a server that never answers is not waited on for ever: {read:?}"
    );
}

/// Answers one connection alone, with every reply in turn, for as long as
/// the client keeps it open.
fn keeping_open(bodies: &[&str]) -> String {
    let (listener, base) = listening();
    let whole = |body: &&str| {
        let length = body.len();
        format!("HTTP/1.1 {FOUND}\r\nContent-Length: {length}\r\n\r\n{body}")
    };
    let replies: Vec<String> = bodies.iter().map(whole).collect();
    thread::spawn(move || {
        let mut streams = listener.iter().flat_map(TcpListener::incoming).flatten();
        let mut reader = streams.next().map(BufReader::new);
        for reply in replies {
            let lines = reader.iter_mut().flat_map(|reader| reader.lines());
            let asked = lines.map_while(Result::ok);
            asked.take_while(|line| !line.is_empty()).for_each(drop);
            let sent = reader.iter_mut().map(BufReader::get_mut);
            sent.for_each(|stream| drop(stream.write_all(reply.as_bytes())));
        }
    });
    base
}

// contract: SRC-8
#[test]
fn site_catalogue_asks_for_files_over_one_connection() {
    let base = keeping_open(&[INDEX, PRESET, PRESET]);
    let source = SiteCatalogue::at(&base).within(SOON);

    let read = [
        source.index(),
        source.preset(PRESET_PATH),
        source.preset(PRESET_PATH),
    ];

    let read = read.map(|file| file.map(|bytes| bytes.len()));
    assert_eq!(read, [INDEX, PRESET, PRESET].map(|text| Ok(text.len())));
}
