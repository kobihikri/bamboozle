//! How the command's exit code tells a script what happened.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use bamboozle_studio::{studio_data_dir, DATA_FOLDER, MACOS};

use super::{files, flag, named, program, said, scratch, studio, vendor, Held};
use super::{ADD, BETWEEN_WORDS, CATALOGUE_DIR, DOWNLOADS, PLAIN, STUDIO_DIR, WRITTEN, YES};

const DONE: i32 = 0;
const FAILED: i32 = 1;
const STUDIO_OPEN: i32 = 2;
const NOT_UNDERSTOOD: i32 = 3;
/// A material the vendor lists and stores as a preset the writer refuses.
const BROKEN: &str = "Polymaker Orphan";
/// A flag the command does not take.
const NO_FLAG: &str = "--sideways";
/// What the usage text begins with.
const TAUGHT: &str = "usage:";
/// What marks a run of this suite as the stand-in for Studio, and the case
/// it is run as.
const STANDS_IN: &str = "BAMBOOZLE_STANDS_IN_FOR_STUDIO";
const WAITING: &str = "an_open_studio_exits_2";
/// Where the second word of Studio's name begins.
const SECOND_WORD: usize = 5;
/// A Studio folder nobody made.
const NOWHERE: &str = "a-studio-folder-nobody-made";

/// Runs the program in plain mode against a fresh Studio folder and a
/// vendor that also lists the broken material. Answers how it ended and
/// the Studio folder's files afterwards.
fn ran(case: &str, words: &[&str]) -> io::Result<(Output, Vec<Held>)> {
    let around = scratch(case)?;
    let (studio, vendor) = (studio(&around)?, vendor(&around, &[BROKEN])?);
    let mut command = program();
    command.arg(flag(PLAIN)).arg(flag(STUDIO_DIR)).arg(&studio);
    command.arg(flag(CATALOGUE_DIR)).arg(&vendor);
    command.arg(flag(DOWNLOADS)).arg(&vendor).args(words);
    command.output().map(|ended| (ended, files(&studio)))
}

// contract: CMD-7, CMD-8
#[test]
fn the_exit_code_says_how_the_run_ended() -> io::Result<()> {
    let ((good, _), add) = (named(), flag(ADD));

    let (done, _) = ran("exit-when-done", &[add, good, flag(YES)])?;
    let (idle, _) = ran("exit-when-nothing-to-do", &[flag(YES)])?;
    let (failed, after) = ran("exit-when-one-failed", &[add, good, add, BROKEN, flag(YES)])?;

    let codes = [&done, &idle, &failed].map(|ended| ended.status.code());
    let said = said(&failed);
    let mut blaming = said.lines().filter(|line| line.contains(BROKEN));
    assert_eq!(codes, [Some(DONE), Some(DONE), Some(FAILED)]);
    assert!(
        after.iter().any(|(name, _)| name == WRITTEN),
        "kept: {said}"
    );
    assert!(blaming.any(|line| !line.contains(good)), "named: {said}");
    Ok(())
}

// contract: CMD-10
#[test]
fn bad_usage_exits_3_with_the_usage_text() -> io::Result<()> {
    let (ended, after) = ran("exit-on-bad-usage", &[NO_FLAG])?;

    let reason = String::from_utf8_lossy(&ended.stderr).into_owned();
    assert_eq!(ended.status.code(), Some(NOT_UNDERSTOOD));
    assert!(reason.contains(NO_FLAG), "the reason: {reason}");
    assert!(reason.contains(TAUGHT), "the usage text: {reason}");
    assert!(said(&ended).is_empty(), "nothing was fetched or said");
    assert!(after.iter().all(|(name, _)| name != WRITTEN));
    Ok(())
}

/// The name Studio's process is listed under on this system.
fn listed_as() -> String {
    if env::consts::OS == MACOS {
        return DATA_FOLDER.to_string();
    }
    let (first, second) = DATA_FOLDER.split_at(SECOND_WORD);
    format!("{first}{BETWEEN_WORDS}{second}").to_lowercase()
}

/// A home folder, the Studio folder this system keeps for its user, laid
/// out with the one machine, and a vendor folder.
fn at_home(case: &str) -> io::Result<(PathBuf, PathBuf, PathBuf)> {
    let home = scratch(case)?;
    let whose = |_: &str| Some(home.to_string_lossy().into_owned());
    let own = studio_data_dir(env::consts::OS, &whose).unwrap_or_default();
    let laid = studio(&home)?;
    let above = fs::create_dir_all(own.parent().unwrap_or(&home));
    above.and_then(|()| fs::rename(laid, &own))?;
    vendor(&home, &[]).map(|vendor| (home, own, vendor))
}

/// A process listed as Studio is: a copy of this suite under Studio's name,
/// run as the one case below and marked, so that it waits for a line nobody
/// types.
fn open_studio(home: &Path) -> io::Result<Child> {
    let stand_in = home.join(listed_as());
    let stand_in = stand_in.with_extension(env::consts::EXE_EXTENSION);
    fs::copy(env::current_exe()?, &stand_in)?;
    let mut command = Command::new(stand_in);
    command.env(STANDS_IN, home).arg(WAITING);
    command.stdin(Stdio::piped()).stdout(Stdio::null()).spawn()
}

/// Whether this run is the stand-in: it then waits until it is closed.
fn stood_in() -> bool {
    let marked = env::var_os(STANDS_IN).is_some();
    marked && io::stdin().read_line(&mut String::new()).is_ok()
}

/// The program asked to install into the Studio folder this system keeps
/// for the user whose home is given.
fn asked_at(home: &Path, vendor: &Path) -> io::Result<Output> {
    let (mut command, (material, _)) = (program(), named());
    let placed = ["HOME", "APPDATA", "XDG_CONFIG_HOME"].map(|variable| (variable, home));
    command.envs(placed).arg(flag(PLAIN));
    command.arg(flag(CATALOGUE_DIR)).arg(vendor);
    command.arg(flag(DOWNLOADS)).arg(vendor);
    command.args([flag(ADD), material, flag(YES)]).output()
}

// contract: CMD-9
#[test]
fn an_open_studio_exits_2_and_nothing_is_written() -> io::Result<()> {
    if stood_in() {
        return Ok(());
    }
    refused_while_open()
}

/// Asks for an install while a process listed as Studio runs.
fn refused_while_open() -> io::Result<()> {
    let (home, own, vendor) = at_home("exit-when-studio-is-open")?;
    let before = files(&own);
    let mut open = open_studio(&home)?;

    let ended = asked_at(&home, &vendor);

    open.kill().and_then(|()| open.wait())?;
    let code = ended.ok().and_then(|ended| ended.status.code());
    assert_eq!(code, Some(STUDIO_OPEN));
    assert_eq!(files(&own), before);
    Ok(())
}

// contract: CMD-14
#[test]
fn where_no_studio_stands_the_run_fails_before_any_vendor_is_asked() -> io::Result<()> {
    let nowhere = scratch("exit-without-studio")?.join(NOWHERE);
    let mut command = program();
    command.arg(flag(PLAIN)).arg(flag(STUDIO_DIR)).arg(&nowhere);

    let ended = command.output()?;

    let (said, (material, _)) = (said(&ended), named());
    let vendor = material.split_whitespace().next().unwrap_or_default();
    assert_eq!(ended.status.code(), Some(FAILED));
    assert!(said.contains(NOWHERE), "names the folder: {said}");
    assert!(!said.contains(vendor), "no vendor was asked: {said}");
    Ok(())
}
