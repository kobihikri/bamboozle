//! A filament the tool cannot install does not stop the others: every
//! ticked filament is tried, each refused one is named, and the command
//! fails so the refusal is not missed.

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_studio::{user_filament_dir, CONFIGURATION};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PRINTER: &str = "Bambu Lab H2C 0.4 nozzle";
/// Two filaments whose stored presets cannot be read, offered before the
/// one that can.
const UNREADABLE: [&str; 2] = ["Broken One", "Broken Two"];
const NOT_A_PRESET: &str = "this is not a preset";
/// Rows one to three ticked, then an empty line to carry the ticks out.
const TICK_ALL: &str = "1\n2\n3\n\n";

fn here(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The filament that can be installed, and where its stored preset is kept.
fn installable() -> (&'static str, PathBuf) {
    let stored = here("../../fixtures/golden/polymaker-ht-pla-pro-h2c/source.json");
    ("Polymaker HT-PLA Pro", stored)
}

/// One file or folder placed at its target.
fn placed(source: &Path, target: &Path) -> io::Result<()> {
    if source.is_dir() {
        return copied(source, target);
    }
    fs::copy(source, target).map(drop)
}

/// Every file under one folder copied under another.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let entries = fs::read_dir(from)?.collect::<io::Result<Vec<_>>>()?;
    let mut each = entries.iter();
    each.try_for_each(|entry| placed(&entry.path(), &to.join(entry.file_name())))
}

/// One catalogue entry offering a material for the printer.
fn entry(material: &str) -> String {
    format!(
        r#"{{"material":"{material}","slicer":"BambuStudio","path":"{material}.json","compatiblePrinters":[{{"fullName":"{PRINTER}"}}]}}"#
    )
}

/// A catalogue folder offering two unreadable filaments and then a good one.
fn offering(folder: &Path) -> io::Result<()> {
    let (good, stored) = installable();
    fs::create_dir_all(folder)?;
    let offered = UNREADABLE.iter().chain([&good]);
    let entries: Vec<String> = offered.map(|material| entry(material)).collect();
    let index = format!(r#"{{"presets":[{}]}}"#, entries.join(","));
    fs::write(folder.join("index.json"), index)?;
    let mut broken = UNREADABLE.iter();
    broken.try_for_each(|material| {
        fs::write(folder.join(format!("{material}.json")), NOT_A_PRESET)
    })?;
    fs::copy(stored, folder.join(format!("{good}.json"))).map(drop)
}

/// An empty scratch folder for one case.
fn fresh(case: &str) -> PathBuf {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let cleared = fs::remove_dir_all(&around);
    assert!(cleared.is_ok() || !around.exists(), "cleared: {cleared:?}");
    around
}

/// A Studio folder with the printer set up, beside that catalogue.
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

/// How the command ended after every row was ticked.
fn all_ticked(folders: &(PathBuf, PathBuf)) -> io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command.args(["catalogue", "choose", "--catalogue-dir"]);
    command.arg(&folders.1).arg("--studio-dir").arg(&folders.0);
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut running = command.stderr(Stdio::piped()).spawn()?;
    let input = running.stdin.take();
    input.map_or(Ok(()), |mut input| input.write_all(TICK_ALL.as_bytes()))?;
    running.wait_with_output()
}

#[test]
fn cli_catalogue_installs_the_rest_when_one_is_refused() -> io::Result<()> {
    let folders = laid_out("catalogue-refused-rest")?;

    all_ticked(&folders)?;

    let (good, _) = installable();
    let name = format!("{good} @{PRINTER}.{PRESET_EXTENSION}");
    let preset = user_filament_dir(&folders.0).join(name);
    assert!(preset.exists(), "the good filament after two refused ones");
    Ok(())
}

#[test]
fn cli_catalogue_names_every_refused_filament_and_fails() -> io::Result<()> {
    let folders = laid_out("catalogue-refused-named")?;

    let ended = all_ticked(&folders)?;

    let (good, _) = installable();
    let aside = String::from_utf8_lossy(&ended.stderr).into_owned();
    let named = |material: &&str| aside.contains(&format!("{material} @{PRINTER}"));
    assert!(UNREADABLE.iter().all(named), "each refused one: {aside}");
    assert!(!named(&good), "not the installed one: {aside}");
    assert!(!ended.status.success(), "a refusal fails the command");
    Ok(())
}
