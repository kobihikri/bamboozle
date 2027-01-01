//! The guided screen in a pseudo-terminal: the program run under the
//! system's `script`, keys typed into it once it has drawn, and everything
//! it drew read back.
#![cfg(unix)]

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::iter;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use std::time::Duration;

use super::dry::{DRY_RUN, MARKED};
use super::offline::{NOWHERE, THROUGH};
use super::{files, flag, name, program, scratch, studio, vendor};
use super::{BETWEEN_WORDS, CATALOGUE_DIR, DOWNLOADS, STUDIO_DIR, WRITTEN};

/// What gives a program a terminal of its own, told to keep no file, and
/// the shell it runs a line in.
const TERMINAL: &str = "script";
/// The variable a browser is named in, and a program that is nowhere.
pub(super) const BROWSER: &str = "BROWSER";
const NO_BROWSER: &str = "no-browser-in-a-test";
const NO_FILE: [&str; 2] = ["-q", "/dev/null"];
const SHELL: [&str; 2] = ["/bin/sh", "-c"];
/// Sizes the window, runs the program and says how the terminal was left.
pub(super) const WHOLE_RUN: &str = r#"stty cols 80 rows 24; "$@"; code=$?; stty -a; exit $code"#;
/// The same, with the window made smaller a little after the program starts.
const RESIZED_RUN: &str = r#"stty cols 80 rows 24; (sleep 2; stty cols 64 rows 18 </dev/tty) </dev/null >/dev/null 2>&1 & "$@"; code=$?; stty -a; exit $code"#;
/// Open the first area, its first action and the first manufacturer by the arrows, once back
/// and in again, tick the first filament, go on, approve, and leave the result.
const INSTALL: &str = "\u{1b}[C\u{1b}[C\u{1b}[D\u{1b}[C\u{1b}[C \r\rq";
/// Leave Home, which ends the program.
pub(super) const LEAVE: &str = "q";
/// What the terminal is sent when the screen is wiped, and when it is left.
const WIPED: &str = "\u{1b}[2J";
const LEFT_THE_SCREEN: &str = "\u{1b}[?1049l";
const COOKED: &str = "icanon";
const RAW: &str = "-icanon";
/// A key the program's first page names.
const ASKING_FIRST: &str = "arrows";
/// What the folder of audits is named after the tool.
const KEPT_IN: &str = "audits";
pub(super) const ONCE: usize = 1;
const TWICE: usize = 2;
const CHUNK: usize = 4096;
pub(super) const PATIENCE: Duration = Duration::from_secs(10);
/// The variable a locale is named in, a locale that draws only ASCII, and
/// an unticked row as ASCII draws it.
pub(super) const LOCALE: &str = "LC_ALL";
pub(super) const ONLY_ASCII: &str = "C";
pub(super) const UNTICKED: &str = "[ ]";

/// The program's words for a Studio folder and a vendor folder laid here.
pub(super) fn asking(around: &Path) -> io::Result<(PathBuf, Vec<OsString>)> {
    let (studio, vendor) = (studio(around)?, vendor(around, &[])?);
    let places = [
        (STUDIO_DIR, &studio),
        (CATALOGUE_DIR, &vendor),
        (DOWNLOADS, &vendor),
    ];
    let word =
        |(place, at): &(usize, &PathBuf)| [flag(*place).into(), at.as_os_str().to_os_string()];
    let run = iter::once(program().get_program().to_os_string());
    let words = run.chain(places.iter().flat_map(word)).collect();
    Ok((studio, words))
}

/// A shell line run in a terminal of its own, with these words as its
/// arguments: asked of `script` as macOS takes it, or as Linux does. No
/// page is opened in a browser of this machine, and no site is reached.
pub(super) fn in_terminal(line: &str, words: &[OsString]) -> Command {
    let ([quiet, nowhere], [shell, run]) = (NO_FILE, SHELL);
    let mut command = Command::new(TERMINAL);
    if cfg!(target_os = "macos") {
        let asked = [quiet, nowhere, shell, run, line, shell];
        command.args(asked).args(words);
    } else {
        let quoted = words
            .iter()
            .map(|word| format!(" '{}'", word.to_string_lossy()));
        let whole = format!(
            "{shell} {run} '{line}' {shell}{}",
            quoted.collect::<String>()
        );
        command.args(["-qec", &whole, nowhere]);
    }
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    command.env(BROWSER, NO_BROWSER).env(THROUGH, NOWHERE);
    command
}

/// Everything the terminal shows, a piece at a time as it arrives.
pub(super) fn reading(shown: Option<ChildStdout>) -> Receiver<Vec<u8>> {
    let (pieces, arriving) = channel();
    thread::spawn(move || {
        let mut piece = [u8::MIN; CHUNK];
        let mut shown = shown;
        let mut next = || {
            let read = shown.as_mut()?.read(&mut piece).ok()?;
            (read > usize::MIN).then(|| piece[..read].to_vec())
        };
        while let Some(arrived) = next() {
            drop(pieces.send(arrived));
        }
    });
    arriving
}

/// Keeps what arrives until the screen was wiped this many times,
/// the terminal closes, or nothing arrives for a long while.
pub(super) fn until(arriving: &Receiver<Vec<u8>>, seen: &mut Vec<u8>, times: usize) {
    let drawn = |seen: &[u8]| String::from_utf8_lossy(seen).matches(WIPED).count();
    while drawn(seen) < times {
        match arriving.recv_timeout(PATIENCE) {
            Ok(piece) => seen.extend(piece),
            Err(_) => break,
        }
    }
}

/// Runs the command, types the keys once the screen was drawn whole this
/// many times, and answers whether it ended well and everything it drew.
pub(super) fn typed(mut command: Command, whole: usize, keys: &str) -> io::Result<(bool, String)> {
    let mut child = command.spawn()?;
    let (arriving, mut seen) = (reading(child.stdout.take()), Vec::new());
    until(&arriving, &mut seen, whole);
    let keyboard = child.stdin.take();
    let sent = keyboard.map(|mut keyboard| keyboard.write_all(keys.as_bytes()));
    until(&arriving, &mut seen, usize::MAX);
    drop(child.kill());
    let ended = child.wait()?.success();
    let typed = sent.is_some_and(|sent| sent.is_ok());
    Ok((ended & typed, String::from_utf8_lossy(&seen).into_owned()))
}

/// Whether the terminal was given back: after the screen was left, input
/// is taken a line at a time again.
fn given_back(drew: &str) -> bool {
    let (_, after) = drew.rsplit_once(LEFT_THE_SCREEN).unwrap_or_default();
    [COOKED, RAW].map(|mode| after.contains(mode)) == [true, false]
}

// contract: CMD-11, CMD-13
#[test]
fn the_guided_path_runs_end_to_end_in_a_pseudo_terminal() -> io::Result<()> {
    let around = scratch("guided-end-to-end")?;
    let (studio, words) = asking(&around)?;

    let (ended, drew) = typed(in_terminal(WHOLE_RUN, &words), ONCE, INSTALL)?;

    let audits = format!("{}{BETWEEN_WORDS}{KEPT_IN}", name());
    let audits = files(&around.join(audits));
    let written = files(&studio);
    assert!(ended, "Enter through the steps ends well: {drew}");
    assert!(written.iter().any(|(name, _)| name == WRITTEN), "{drew}");
    assert!(given_back(&drew), "the terminal is as it was found: {drew}");
    assert!(audits.iter().any(|(_, lines)| !lines.is_empty()), "kept");
    Ok(())
}

// contract: CMD-12
#[test]
fn a_resize_redraws_the_same_state() -> io::Result<()> {
    let around = scratch("guided-resize")?;
    let (studio, words) = asking(&around)?;
    let before = files(&studio);

    let (ended, drew) = typed(in_terminal(RESIZED_RUN, &words), TWICE, LEAVE)?;

    let again = drew.splitn(TWICE + ONCE, WIPED).last().unwrap_or_default();
    assert!(drew.matches(WIPED).count() >= TWICE, "drawn again: {drew}");
    assert!(again.contains(ASKING_FIRST), "in the same state: {again}");
    assert!(ended, "left well: {drew}");
    assert!(given_back(&drew), "the terminal is given back: {drew}");
    assert_eq!(files(&studio), before);
    Ok(())
}

// contract: CMD-15
#[test]
fn the_screen_says_a_dry_run_and_draws_ascii_where_the_locale_asks() -> io::Result<()> {
    let around = scratch("guided-dry-ascii")?;
    let (studio, mut words) = asking(&around)?;
    words.push(flag(DRY_RUN).into());
    let mut command = in_terminal(WHOLE_RUN, &words);
    command.env(LOCALE, ONLY_ASCII);

    let (ended, drew) = typed(command, ONCE, INSTALL)?;

    let written = files(&studio);
    let shows = [MARKED, UNTICKED].map(|shown| drew.contains(shown));
    assert!(ended, "ends well: {drew}");
    assert_eq!(shows, [true, true], "a dry run, in ASCII: {drew}");
    assert!(drew.is_ascii(), "nothing outside ASCII");
    assert!(written.iter().all(|(name, _)| name != WRITTEN), "unwritten");
    Ok(())
}
