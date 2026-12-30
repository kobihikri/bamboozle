//! In a terminal, `bamboozle catalogue choose` is a checkbox screen driven by
//! keys: space ticks the filament under the cursor, enter carries the ticks
//! out, and q leaves with nothing changed. The command is run inside a
//! pseudo-terminal that the system's `script` tool provides.
#![cfg(target_os = "macos")]

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_studio::{user_filament_dir, CONFIGURATION};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const STORED: &str = "../../fixtures/golden/polymaker-ht-pla-pro-h2c/source.json";
const SYSTEM: &str = "../../fixtures/studio-system";
const FILAMENT: &str = "Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle";
/// Long enough for the command to draw its screen before a key is sent.
const SETTLE: Duration = Duration::from_millis(1500);
/// How many such waits the command is given to end by itself.
const PATIENCE: usize = 4;
const TICK_THEN_APPLY: &[&str] = &[" ", "\r"];
const TICK_THEN_LEAVE: &[&str] = &[" ", "q"];

fn here(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// A Studio folder with an H2C set up and its system profiles, and a
/// catalogue folder offering one filament for it.
fn laid_out(case: &str) -> io::Result<(PathBuf, PathBuf)> {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let cleared = fs::remove_dir_all(&around);
    assert!(
        cleared.is_ok() || !around.exists(),
        "the scratch folder is gone: {cleared:?}"
    );
    let (studio, catalogue) = (around.join("studio"), around.join("catalogue"));
    fs::create_dir_all(&studio)?;
    Command::new("/bin/cp")
        .arg("-R")
        .arg(here(SYSTEM))
        .arg(studio.join("system"))
        .status()?;
    fs::write(
        studio.join(CONFIGURATION),
        r#"{"models":[{"model":"Bambu Lab H2C","nozzle_diameter":"0.4"}]}"#,
    )?;
    fs::create_dir_all(catalogue.join("preset"))?;
    fs::write(
        catalogue.join("index.json"),
        r#"{"presets":[{"material":"Polymaker HT-PLA Pro","slicer":"BambuStudio","path":"preset/ht.json","compatiblePrinters":[{"fullName":"Bambu Lab H2C 0.4 nozzle"}]}]}"#,
    )?;
    fs::copy(here(STORED), catalogue.join("preset/ht.json"))?;
    Ok((studio, catalogue))
}

/// Runs the command, sends it these keys one at a time, and demands that it
/// then ends by itself; a command still waiting is stopped.
fn pressed(command: &mut Command, keys: &[&str]) -> io::Result<()> {
    let mut running = command.spawn()?;
    let mut input = running.stdin.take();
    keys.iter().try_for_each(|key| {
        thread::sleep(SETTLE);
        let sent = input.as_mut().map(|input| input.write_all(key.as_bytes()));
        sent.unwrap_or(Ok(()))
    })?;
    let mut looks = usize::MIN..PATIENCE;
    let ended = looks.any(|_| {
        thread::sleep(SETTLE);
        matches!(running.try_wait(), Ok(Some(_)))
    });
    drop(input);
    running.kill().and_then(|()| running.wait()).map(drop)?;
    assert!(ended, "the command ended by itself after the keys");
    Ok(())
}

/// Whether the filament stands in Studio's folder after these keys were
/// pressed on the screen, one at a time.
fn stands_after(case: &str, keys: &[&str]) -> io::Result<bool> {
    let (studio, catalogue) = laid_out(case)?;
    let mut command = Command::new("/usr/bin/script");
    command.args([
        "-q",
        "/dev/null",
        env!("CARGO_BIN_EXE_bamboozle"),
        "--catalogue-dir",
    ]);
    command.arg(&catalogue).arg("--studio-dir").arg(&studio);
    pressed(command.stdin(Stdio::piped()).stdout(Stdio::null()), keys)?;
    let preset = user_filament_dir(&studio).join(format!("{FILAMENT}.{PRESET_EXTENSION}"));
    Ok(preset.exists())
}

#[test]
fn cli_screen_installs_what_space_ticked_when_enter_is_pressed() -> io::Result<()> {
    assert!(
        stands_after("screen-applies", TICK_THEN_APPLY)?,
        "ticked with space, applied with enter"
    );
    Ok(())
}

#[test]
fn cli_screen_changes_nothing_when_left_with_q() -> io::Result<()> {
    assert!(
        !stands_after("screen-leaves", TICK_THEN_LEAVE)?,
        "ticked, then left without applying"
    );
    Ok(())
}
