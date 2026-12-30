//! The catalogue command says what it is doing while it does it: that it is
//! fetching the vendor's list, how many filaments it found, and at the end
//! how many it installed and removed.

use bamboozle_studio::CONFIGURATION;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

const FETCHING: &str = "Fetching the filament list";
const FOUND: &str = "Found 1 filament for your printers";
const SUMMARY: &str = "Done: 1 installed, 0 removed";

fn here(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Every file under one folder copied under another.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let entries = fs::read_dir(from)?.collect::<io::Result<Vec<_>>>()?;
    let mut each = entries.iter();
    each.try_for_each(|entry| placed(&entry.path(), &to.join(entry.file_name())))
}

/// One file, or one folder with all it holds, placed at its target.
fn placed(source: &Path, target: &Path) -> io::Result<()> {
    if source.is_dir() {
        return copied(source, target);
    }
    fs::copy(source, target).map(drop)
}

/// A catalogue folder offering one filament that can be installed.
fn offering(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let index = r#"{"presets":[{"material":"Polymaker HT-PLA Pro","slicer":"BambuStudio","path":"good.json","compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#;
    fs::write(folder.join("index.json"), index)?;
    let stored = here("../../fixtures/golden/polymaker-ht-pla-pro-h2c/source.json");
    fs::copy(stored, folder.join("good.json")).map(drop)
}

/// An empty scratch folder for one case.
fn fresh(case: &str) -> PathBuf {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let cleared = fs::remove_dir_all(&around);
    assert!(cleared.is_ok() || !around.exists(), "cleared: {cleared:?}");
    around
}

/// A Studio folder with one printer set up, beside that catalogue.
fn laid_out(case: &str) -> io::Result<(PathBuf, PathBuf)> {
    let around = fresh(case);
    let (studio, offered) = (around.join("studio"), around.join("offered"));
    copied(
        &here("../../fixtures/studio-system"),
        &studio.join("system"),
    )?;
    let settings = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
    fs::write(studio.join(CONFIGURATION), settings)?;
    offering(&offered)?;
    Ok((studio, offered))
}

/// The command started on those folders, waiting for its rows.
fn started(folders: &(PathBuf, PathBuf)) -> io::Result<Child> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command.args(["catalogue", "choose", "--catalogue-dir"]);
    command.arg(&folders.1).arg("--studio-dir").arg(&folders.0);
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    command.stderr(Stdio::piped()).spawn()
}

/// How the command ended once row one was ticked and applied.
fn ticked(mut running: Child) -> io::Result<Output> {
    let input = running.stdin.take();
    input.map_or(Ok(()), |mut input| writeln!(input, "1\n"))?;
    running.wait_with_output()
}

/// Everything the command said aside for one case.
fn printed(case: &str) -> io::Result<String> {
    let folders = laid_out(case)?;
    let ended = ticked(started(&folders)?)?;
    Ok(String::from_utf8_lossy(&ended.stderr).into_owned())
}

#[test]
fn cli_progress_says_it_is_fetching_before_it_lists() -> io::Result<()> {
    let output = printed("progress-fetching")?;

    let fetching = output.find(FETCHING);
    let found = output.find(FOUND);
    assert!(fetching.is_some(), "no fetching line in: {output}");
    assert!(fetching < found, "the count comes after fetching: {output}");
    Ok(())
}

#[test]
fn cli_progress_ends_with_a_summary() -> io::Result<()> {
    let output = printed("progress-summary")?;

    let last = output.lines().last().unwrap_or_default();
    assert!(last.contains(SUMMARY), "last line was: {last}");
    Ok(())
}
