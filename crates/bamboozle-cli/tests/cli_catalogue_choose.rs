//! `bamboozle catalogue choose` shows the checkbox list, takes the row
//! numbers typed, and carries the ticks out: a ticked filament is installed
//! in Studio's folder and noted in the tool's record, an unticked one the
//! tool installed is removed from both.

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_studio::{user_filament_dir, CONFIGURATION};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const STORED: &str = "../../fixtures/golden/polymaker-ht-pla-pro-h2c/source.json";
const SYSTEM: &str = "../../fixtures/studio-system";
const SETTINGS: &str = r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#;
const INDEX: &str = r#"{"presets":[{"material":"Polymaker HT-PLA Pro","slicer":"BambuStudio",
  "path":"preset/ht-pla-pro.json","compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#;
const FILAMENT: &str = "Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle";
/// Row one typed, then an empty line to carry the ticks out.
const TICK_FIRST: &str = "1\n\n";
const NO_TICK: &str = "\n";

fn here(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Every file under one folder copied under another.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let entries = fs::read_dir(from)?.collect::<io::Result<Vec<_>>>()?;
    entries.iter().try_for_each(|entry| {
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        let folder = source.is_dir();
        let placed = || fs::copy(&source, &target).map(drop);
        if folder {
            copied(&source, &target)
        } else {
            placed()
        }
    })
}

/// A Studio folder with one printer set up and its system profiles, and a
/// catalogue folder offering one filament for that printer.
fn laid_out(case: &str) -> io::Result<(PathBuf, PathBuf)> {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let cleared = fs::remove_dir_all(&around);
    assert!(
        cleared.is_ok() || !around.exists(),
        "the scratch folder is gone: {cleared:?}"
    );
    let (studio, catalogue) = (around.join("studio"), around.join("catalogue"));
    copied(&here(SYSTEM), &studio.join("system"))?;
    fs::write(studio.join(CONFIGURATION), SETTINGS)?;
    fs::create_dir_all(catalogue.join("preset"))?;
    fs::write(catalogue.join("index.json"), INDEX)?;
    fs::copy(here(STORED), catalogue.join("preset/ht-pla-pro.json"))?;
    Ok((studio, catalogue))
}

/// What the command printed after these lines were typed to it.
fn chosen(folders: &(PathBuf, PathBuf), typed: &str) -> io::Result<String> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command
        .args(["catalogue", "choose", "--catalogue-dir"])
        .arg(&folders.1);
    command.arg("--studio-dir").arg(&folders.0);
    let mut running = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    running
        .stdin
        .take()
        .map_or(Ok(()), |mut input| input.write_all(typed.as_bytes()))?;
    let ended = running.wait_with_output()?;
    Ok(String::from_utf8_lossy(&ended.stdout).into_owned())
}

/// Whether the filament's preset stands in Studio's folder, and what the
/// tool's record holds.
fn standing(studio: &Path) -> (bool, String) {
    let preset = user_filament_dir(studio).join(format!("{FILAMENT}.{PRESET_EXTENSION}"));
    let record = fs::read_to_string(studio.join("bamboozle/installed.txt"));
    (preset.exists(), record.unwrap_or_default())
}

#[test]
fn cli_catalogue_choose_installs_a_ticked_filament() -> io::Result<()> {
    let folders = laid_out("catalogue-choose-installs")?;

    let said = chosen(&folders, TICK_FIRST)?;

    assert!(
        said.contains(&format!("installed: {FILAMENT}")),
        "the install is said: {said}"
    );
    assert_eq!(
        standing(&folders.0),
        (true, format!("{FILAMENT}\n")),
        "installed and recorded"
    );
    Ok(())
}

#[test]
fn cli_catalogue_choose_removes_an_unticked_filament() -> io::Result<()> {
    let folders = laid_out("catalogue-choose-removes")?;
    chosen(&folders, TICK_FIRST)?;

    let said = chosen(&folders, TICK_FIRST)?;

    assert!(
        said.contains(&format!("removed: {FILAMENT}")),
        "the removal is said: {said}"
    );
    assert_eq!(
        standing(&folders.0),
        (false, String::new()),
        "removed and forgotten"
    );
    Ok(())
}

#[test]
fn cli_catalogue_choose_changes_nothing_without_a_tick() -> io::Result<()> {
    let folders = laid_out("catalogue-choose-nothing")?;

    let said = chosen(&folders, NO_TICK)?;

    assert!(
        said.contains(&format!("[ ] 1 {FILAMENT}")),
        "the list is shown: {said}"
    );
    assert_eq!(
        standing(&folders.0),
        (false, String::new()),
        "nothing installed, nothing recorded"
    );
    Ok(())
}
