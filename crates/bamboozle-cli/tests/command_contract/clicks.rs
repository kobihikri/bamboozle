//! A manufacturer whose own site refuses programs, on a machine that reaches
//! no site at all: its filaments are there all the same, and no page is
//! opened. Where the person has the manufacturer's own file, that is read.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::laid::{studio, vendor, PACKAGE};
use super::screen::{asking, in_terminal, typed, BROWSER, ONCE, WHOLE_RUN};
use super::vendors::second;
use super::{files, flag, program, scratch};
use super::{ADD, CATALOGUE_DIR, DOWNLOADS, PLAIN, STUDIO_DIR, WRITTEN, YES};

/// A stand-in for a browser, which notes that it was asked for a page.
const NOTES: &str = "#!/bin/sh\necho \"$1\" >> OPENED\n";
const RUNNABLE: u32 = 0o755;
/// Down to the second manufacturer and into it, its first filament, the
/// review, the approval, and out.
const INSTALLS: &str = "\r\r\u{1b}[B\r \r\rq";
/// What every preset made of open data says of itself.
const GATHERED: &str = "Generated from the Open";
/// The folders looked in, run by run: one that is not there, the one the
/// manufacturer's own file was saved to, and the first again.
const LOOKED_IN: &str = "none saved none";

/// The presets written for the second manufacturer, as text. What stands beside
/// each says when it was written, and so differs from run to run.
fn written(studio: &Path) -> Vec<String> {
    let (maker, _) = second().split_once(' ').unwrap_or_default();
    let made = files(studio).into_iter();
    let kind = |name: &str| Path::new(name).extension().map(ToOwned::to_owned);
    let made = made.filter(|(name, _)| name.starts_with(maker) && kind(name) == kind(WRITTEN));
    made.map(|(_, held)| String::from_utf8_lossy(&held).into_owned())
        .collect()
}

fn gathered(made: &[String]) -> bool {
    made.iter().any(|text| text.contains(GATHERED))
}

/// A browser that notes each page it is asked for, and where it notes it.
fn browser(around: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let [browser, opened] = ["browser", "opened"].map(|name| around.join(name));
    let notes = NOTES.replace("OPENED", &opened.to_string_lossy());
    let runs = Permissions::from_mode(RUNNABLE);
    let laid = fs::write(&browser, notes);
    let laid = laid.and_then(|()| fs::set_permissions(&browser, runs));
    laid.map(|()| (browser, opened))
}

/// The program on a machine with no download: its Studio folder, where its
/// browser notes the pages it was asked for, and the command.
fn machine(case: &str) -> io::Result<(PathBuf, PathBuf, Command)> {
    let around = scratch(case)?;
    let (studio, mut words) = asking(&around)?;
    let (browser, opened) = browser(&around)?;
    words.pop();
    words.push(around.into());
    let mut command = in_terminal(WHOLE_RUN, &words);
    command.env(BROWSER, browser);
    Ok((studio, opened, command))
}

// contract: CMD-19
#[test]
fn esun_arrives_with_no_page_opened() -> io::Result<()> {
    let (studio, opened, command) = machine("esun-by-itself")?;

    let (ended, drew) = typed(command, ONCE, INSTALLS)?;

    let made = written(&studio);
    assert!(gathered(&made), "installed from open data: {drew}");
    assert!(ended & !opened.exists(), "and nobody was sent to a page");
    Ok(())
}

/// Adds the second manufacturer's filament to a new Studio folder with these
/// downloads, and answers what was written.
fn added(around: &Path, downloads: &Path) -> io::Result<Vec<String>> {
    let (studio, vendor) = (studio(around)?, vendor(around, &[])?);
    let mut command = program();
    command.arg(flag(PLAIN)).arg(flag(STUDIO_DIR)).arg(&studio);
    command.arg(flag(CATALOGUE_DIR)).arg(&vendor);
    command.arg(flag(DOWNLOADS)).arg(downloads);
    command.args([flag(ADD), second(), flag(YES)]).output()?;
    let made = written(&studio);
    fs::remove_dir_all(&studio).map(|()| made)
}

/// A machine where the manufacturer's own file was saved to one folder, and
/// every folder looked in, in the order of the runs.
fn saved(case: &str) -> io::Result<(PathBuf, Vec<PathBuf>)> {
    let around = scratch(case)?;
    let folders = LOOKED_IN.split(' ').map(|name| around.join(name));
    let folders: Vec<PathBuf> = folders.collect();
    let saved = folders.get(ONCE).cloned().unwrap_or_default();
    let place = saved.join(Path::new(PACKAGE).file_name().unwrap_or_default());
    let laid = fs::create_dir_all(&saved).and_then(|()| fs::copy(PACKAGE, place));
    laid.map(|_| (around, folders))
}

// contract: CMD-19
#[test]
fn esun_arrives_from_its_own_file_where_there_is_one() -> io::Result<()> {
    let (around, folders) = saved("esun-own-file")?;

    let runs = folders.iter().map(|downloads| added(&around, downloads));
    let runs: Vec<Vec<String>> = runs.collect::<io::Result<_>>()?;

    let open: Vec<bool> = runs.iter().map(|made| gathered(made)).collect();
    assert!(runs.iter().all(|made| !made.is_empty()), "each installed");
    assert_eq!(open, [true, false, false], "its own, once there is a file");
    assert_eq!(runs.last(), runs.get(ONCE), "and that file was kept");
    Ok(())
}
