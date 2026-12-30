//! `bamboozle verify filament` re-reads what an import wrote: it is satisfied by
//! an untouched import, names a value that no longer stands, fails when the
//! file is gone, and demands a cloud setting id only when asked to.

use bamboozle_preset::{FROM_KEY, SETTING_ID_KEY, USER_ORIGIN};
use bamboozle_studio::INFO_EXTENSION;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const STANDS: i32 = 0;
const FAILED: i32 = 1;
/// No flag beyond the ones every verification here is given.
const UNASKED: &[&str] = &[];

/// A scratch Studio directory the golden bundle was imported into.
fn imported(case: &str) -> io::Result<PathBuf> {
    let studio = scratch(case)?;
    import(&golden_bundle(), &studio, &system_profiles()).output()?;
    Ok(studio)
}

fn verify(studio: &Path, flags: &[&str]) -> io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    command.args(["verify", "filament"]).arg(golden_bundle());
    command.arg("--studio-dir").arg(studio);
    command.arg("--system-dir").arg(system_profiles());
    command.args(flags).output()
}

/// What verification answers once something was done to the imported preset.
fn after(studio: &Path, done: fn(&Path) -> io::Result<()>, flags: &[&str]) -> io::Result<Output> {
    let file = presets(studio).into_iter().next().unwrap_or_default();
    done(&file)?;
    verify(studio, flags)
}

/// The origin the import wrote, changed as a sync might change a value.
fn reverted(preset: &Path) -> io::Result<()> {
    let text = fs::read_to_string(preset)?;
    fs::write(preset, text.replace(USER_ORIGIN, "Vendor"))
}

/// The cloud's setting id written into the preset's `.info`, as a sync does.
fn assigned(preset: &Path) -> io::Result<()> {
    let info = preset.with_extension(INFO_EXTENSION);
    let unassigned = format!("{SETTING_ID_KEY} = ");
    let text = fs::read_to_string(&info)?;
    fs::write(
        info,
        text.replace(&unassigned, &format!("{unassigned}PFUS0123456789")),
    )
}

/// The preset deleted, as a sync that lost it would leave things.
fn removed(preset: &Path) -> io::Result<()> {
    fs::remove_file(preset)
}

/// The flag that demands the cloud assigned a setting id.
fn synced() -> &'static [&'static str] {
    &["--synced"]
}

fn codes(ended: &[Output]) -> Vec<Option<i32>> {
    ended.iter().map(|output| output.status.code()).collect()
}

fn said(ended: &[Output], at: usize) -> String {
    let output = ended.get(at).map(|output| output.stderr.clone());
    String::from_utf8_lossy(&output.unwrap_or_default()).into_owned()
}

#[test]
fn cli_verify_names_a_reverted_value() -> io::Result<()> {
    let studio = imported("verify-reverted")?;

    let runs = [
        verify(&studio, UNASKED),
        after(&studio, reverted, UNASKED),
        after(&studio, removed, UNASKED),
    ];
    let ended: Vec<Output> = runs.into_iter().collect::<io::Result<_>>()?;

    let expected = [Some(STANDS), Some(FAILED), Some(FAILED)];
    let named = said(&ended, usize::from(true)).contains(FROM_KEY);
    assert_eq!(codes(&ended), expected, "stands, then fails twice");
    assert!(named, "naming the value that changed");
    Ok(())
}

#[test]
fn cli_verify_demands_a_setting_id_when_asked() -> io::Result<()> {
    let studio = imported("verify-synced")?;

    let runs = [
        verify(&studio, UNASKED),
        verify(&studio, synced()),
        after(&studio, assigned, synced()),
    ];
    let ended: Vec<Output> = runs.into_iter().collect::<io::Result<_>>()?;

    let expected = [Some(STANDS), Some(FAILED), Some(STANDS)];
    let named = said(&ended, usize::from(true)).contains(SETTING_ID_KEY);
    assert_eq!(codes(&ended), expected, "demanded only when asked");
    assert!(named, "naming what it lacks");
    Ok(())
}
