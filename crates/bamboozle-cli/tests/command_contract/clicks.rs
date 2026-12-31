//! A manufacturer whose site refuses programs, in a pseudo-terminal: its page
//! is opened, the file is taken when it lands, and it is kept. The browser is
//! a stand-in that saves the file as a browser does.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::Receiver;

use super::laid::PACKAGE;
use super::screen::{asking, in_terminal, reading, typed, until};
use super::screen::{BROWSER, LOCALE, ONCE, ONLY_ASCII, PATIENCE, UNTICKED, WHOLE_RUN};
use super::{files, scratch};

/// The stand-ins for a browser, named in the variable for it: one
/// notes the page and saves the file, under another name until it is whole;
/// one saves nothing.
const SAVES: &str = "#!/bin/sh\necho \"$1\" >> OPENED\ncp FILE PLACE.part && mv PLACE.part PLACE\n";
const SAVES_NOTHING: &str = "#!/bin/sh\n";
const RUNNABLE: u32 = 0o755;
/// Down to the second manufacturer and into it; then its first filament,
/// the review, the approval, and out.
const OPENS: &str = "\r\r\u{1b}[B\r";
const INSTALLS: &str = " r\rq";
/// What the page of a wait calls its key, and the key that leaves.
const WAITING: &str = "waiting";
const LEAVES: &str = "q";
/// What the name of a file made of the second manufacturer's begins with.
const MAKER: &str = "eSUN";

/// A machine: its browser, the folder that saves to, and the pages it opened.
struct Machine {
    around: PathBuf,
    browser: PathBuf,
    downloads: PathBuf,
    opened: PathBuf,
}

fn machine(case: &str, saves: &str) -> io::Result<Machine> {
    let (around, file) = (scratch(case)?, fs::canonicalize(PACKAGE)?);
    let [browser, downloads, opened] = ["browser", "saved", "opened"].map(|name| around.join(name));
    let place = downloads.join(file.file_name().unwrap_or_default());
    let named = [("OPENED", &opened), ("FILE", &file), ("PLACE", &place)];
    let saves = named.iter().fold(saves.to_string(), |text, (name, at)| {
        text.replace(name, &at.to_string_lossy())
    });
    let laid = fs::create_dir_all(&downloads).and_then(|()| fs::write(&browser, saves));
    let runs = Permissions::from_mode(RUNNABLE);
    let laid = laid.and_then(|()| fs::set_permissions(&browser, runs));
    laid.map(|()| Machine {
        around,
        browser,
        downloads,
        opened,
    })
}

/// The program on that machine, looking where its browser saves, and the
/// Studio folder it writes in.
fn command(machine: &Machine) -> io::Result<(PathBuf, Command)> {
    let (studio, mut words) = asking(&machine.around)?;
    words.pop();
    words.push(machine.downloads.clone().into());
    let mut command = in_terminal(WHOLE_RUN, &words);
    command.env(LOCALE, ONLY_ASCII);
    command.env(BROWSER, &machine.browser);
    Ok((studio, command))
}

/// Keeps what arrives until it says this, or nothing arrives for long.
fn heard(arriving: &Receiver<Vec<u8>>, seen: &mut Vec<u8>, said: &str) {
    while !String::from_utf8_lossy(seen).contains(said) {
        match arriving.recv_timeout(PATIENCE) {
            Ok(piece) => seen.extend(piece),
            Err(_) => break,
        }
    }
}

/// Opens the second manufacturer, and types the rest once this is shown.
fn opened(mut command: Command, (shown, rest): (&str, &str)) -> io::Result<String> {
    let mut child = command.spawn()?;
    let (arriving, mut seen) = (reading(child.stdout.take()), Vec::new());
    let mut keyboard = child.stdin.take();
    let mut press = |keys: &str| {
        let keyboard = keyboard.as_mut();
        keyboard.map(|to| to.write_all(keys.as_bytes()))
    };
    until(&arriving, &mut seen, ONCE);
    let began = press(OPENS);
    heard(&arriving, &mut seen, shown);
    let went_on = press(rest);
    until(&arriving, &mut seen, usize::MAX);
    drop(child.kill());
    let sent: io::Result<()> = [began, went_on].into_iter().flatten().collect();
    sent.and(child.wait())
        .map(|_| String::from_utf8_lossy(&seen).into_owned())
}

/// Whether a filament of the second manufacturer is in this folder.
fn installed(studio: &Path) -> bool {
    let written = files(studio);
    written.iter().any(|(name, _)| name.starts_with(MAKER))
}

// contract: CMD-19
#[test]
fn esun_needs_one_click_and_never_another() -> io::Result<()> {
    let machine = machine("guided-one-click", SAVES)?;

    let (studio, first) = command(&machine)?;
    let drew = opened(first, (UNTICKED, INSTALLS));
    let clicked = installed(&studio);
    let gone = [&machine.downloads, &studio].map(fs::remove_dir_all);
    let (studio, second) = command(&machine)?;
    let again = typed(second, ONCE, &[OPENS, INSTALLS].concat());

    assert!(clicked, "installed from the file that landed: {drew:?}");
    assert!(gone.iter().all(Result::is_ok), "then all is gone: {gone:?}");
    assert!(installed(&studio), "and once more, unasked: {again:?}");
    let pages = fs::read_to_string(&machine.opened).unwrap_or_default();
    assert_eq!(pages.lines().count(), ONCE, "opened once: {pages}");
    Ok(())
}

// contract: CMD-19
#[test]
fn esun_needs_one_click_or_the_person_leaves() -> io::Result<()> {
    let machine = machine("guided-no-click", SAVES_NOTHING)?;

    let (studio, command) = command(&machine)?;
    let before = files(&studio);
    let drew = opened(command, (WAITING, LEAVES))?;

    assert!(drew.contains(WAITING), "the wait is shown: {drew}");
    assert_eq!(files(&studio), before, "and leaving it changes nothing");
    Ok(())
}
