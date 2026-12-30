//! `bamboozle catalogue list` reads the catalogue from a site when no folder
//! is named: the site `--catalogue-url` names, or else the vendor's own, and
//! the usage text teaches both.

use bamboozle_studio::CONFIGURATION;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;

const SETTINGS: &str = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
const INDEX: &str = r#"{"presets":[{"material":"Maker PETG","slicer":"BambuStudio",
  "path":"preset/petg.json","compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#;
const SHOWN: &str = "[ ] 1 Maker PETG @Bambu Lab H2C 0.4 nozzle\n";
const LOCAL: &str = "127.0.0.1:0";
const REQUEST_ROOM: usize = 4096;
const REFUSED: i32 = 1;

/// A Studio folder with one printer set up.
fn studio(case: &str) -> io::Result<PathBuf> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    fs::create_dir_all(&folder)?;
    fs::write(folder.join(CONFIGURATION), SETTINGS)?;
    Ok(folder)
}

/// A site on this machine that answers its first request with the index,
/// and the address it listens at.
fn site() -> io::Result<String> {
    let listener = TcpListener::bind(LOCAL)?;
    let address = format!("http://{}", listener.local_addr()?);
    thread::spawn(move || -> io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        stream.read(&mut [u8::MIN; REQUEST_ROOM]).map(drop)?;
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            INDEX.len()
        );
        stream.write_all(format!("{head}{INDEX}").as_bytes())
    });
    Ok(address)
}

/// The command run with these words.
fn run(words: &[&str]) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_bamboozle"))
        .args(words)
        .output()
}

#[test]
fn cli_catalogue_site_lists_what_a_site_offers() -> io::Result<()> {
    let folder = studio("catalogue-site-lists")?;
    let address = site()?;

    let ended = run(&[
        "catalogue",
        "list",
        "--catalogue-url",
        &address,
        "--studio-dir",
        &folder.to_string_lossy(),
    ])?;

    assert_eq!(
        String::from_utf8_lossy(&ended.stdout),
        SHOWN,
        "the site's offer for the printer set up"
    );
    assert!(ended.status.success(), "the list is no refusal");
    Ok(())
}

#[test]
fn cli_catalogue_site_refuses_a_site_that_does_not_answer() -> io::Result<()> {
    let folder = studio("catalogue-site-refuses")?;
    let closed = format!("http://{}", TcpListener::bind(LOCAL)?.local_addr()?);

    let ended = run(&[
        "catalogue",
        "list",
        "--catalogue-url",
        &closed,
        "--studio-dir",
        &folder.to_string_lossy(),
    ])?;

    assert_eq!(
        ended.status.code(),
        Some(REFUSED),
        "a site that is not there is a refusal"
    );
    assert!(ended.stdout.is_empty(), "and nothing is listed");
    Ok(())
}

#[test]
fn cli_catalogue_site_is_taught_by_usage() -> io::Result<()> {
    let ended = run(&["help"])?;

    let taught = String::from_utf8_lossy(&ended.stderr);
    assert!(
        taught.contains("catalogue list|choose"),
        "both catalogue verbs are taught: {taught}"
    );
    assert!(
        taught.contains("--catalogue-url <url>"),
        "and the site flag: {taught}"
    );
    Ok(())
}
