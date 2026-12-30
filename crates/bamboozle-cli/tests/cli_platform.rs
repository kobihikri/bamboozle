//! With no `--studio-dir`, the command finds Studio's data folder the way
//! this system places it; a folder named on the command line outranks that.

use bamboozle_studio::{studio_data_dir, APPDATA_VARIABLE, HOME_VARIABLE, XDG_CONFIG_VARIABLE};
use std::env::consts::OS;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

/// Whether a command, run as a user whose home on any system is this
/// folder, exits 0.
fn done_at_home(command: &mut Command, home: &Path) -> io::Result<bool> {
    let homed = command.env(HOME_VARIABLE, home).env(APPDATA_VARIABLE, home);
    let ended = homed.env_remove(XDG_CONFIG_VARIABLE).output()?;
    Ok(ended.status.success())
}

/// Where this system keeps Studio's data for a user at home in this folder.
fn studio_of(home: &Path) -> PathBuf {
    let held = home.to_string_lossy().into_owned();
    let variable = |name: &str| (name != XDG_CONFIG_VARIABLE).then(|| held.clone());
    studio_data_dir(OS, &variable).unwrap_or_default()
}

#[test]
fn cli_platform_finds_studio_unasked() -> io::Result<()> {
    let home = scratch("platform-unasked")?;
    let mut unasked = Command::new(env!("CARGO_BIN_EXE_bamboozle"));
    unasked.args(["import", "filament"]).arg(golden_bundle());
    unasked.arg("--system-dir").arg(system_profiles());
    unasked.arg("--skip-running-check");

    let done = done_at_home(&mut unasked, &home)?;

    assert!(done, "the import with no folder named exits 0");
    assert!(
        !presets(&studio_of(&home)).is_empty(),
        "into the folder this system keeps"
    );
    Ok(())
}

#[test]
fn cli_platform_flag_outranks_the_default() -> io::Result<()> {
    let home = scratch("platform-home")?;
    let named = scratch("platform-named")?;
    let mut asked = import(&golden_bundle(), &named, &system_profiles());

    let done = done_at_home(&mut asked, &home)?;

    assert!(done, "the import with a folder named exits 0");
    assert!(
        !presets(&named).is_empty(),
        "into the folder the flag named"
    );
    assert!(
        presets(&studio_of(&home)).is_empty(),
        "and not into the system's"
    );
    Ok(())
}
