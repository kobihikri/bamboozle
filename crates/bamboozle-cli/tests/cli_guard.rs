//! The command uses the installer's refusals: a preset that changed since it
//! was imported is overwritten only under `--replace`, and a name one of
//! Studio's system presets holds is refused.

use bamboozle_preset::{ZipBundleReader, PRESET_EXTENSION, USER_ORIGIN};
use bamboozle_studio::FILAMENT_KIND;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Output;

mod support;
use support::{golden_bundle, import, presets, scratch, system_profiles};

const REFUSED: i32 = 1;
const DONE: i32 = 0;
/// What the import's own origin is changed to, as an edit in Studio might.
const EDITED: &str = "Edited";

/// The golden import into a Studio directory, run with more flags.
fn imported(studio: &Path, flags: &[&str]) -> io::Result<Output> {
    let mut command = import(&golden_bundle(), studio, &system_profiles());
    command.args(flags).output()
}

/// The text of the one preset a Studio directory holds.
fn standing(studio: &Path) -> String {
    let file = presets(studio).into_iter().next().unwrap_or_default();
    fs::read_to_string(file).unwrap_or_default()
}

/// The imported preset changed on disk.
fn edited(studio: &Path) -> io::Result<()> {
    let file = presets(studio).into_iter().next().unwrap_or_default();
    fs::write(file, standing(studio).replace(USER_ORIGIN, EDITED))
}

fn filaments(system: &Path) -> PathBuf {
    system.join("BBL").join(FILAMENT_KIND)
}

/// Every system profile of one folder copied into another.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let mut shipped = fs::read_dir(from)?.flatten();
    shipped.try_for_each(|file| fs::copy(file.path(), to.join(file.file_name())).map(drop))
}

/// A system profile set that also holds a profile named as the golden
/// bundle's own preset is.
fn system_holding_the_name(case: &str) -> io::Result<PathBuf> {
    let system = scratch(case)?;
    let held = filaments(&system);
    copied(&filaments(&system_profiles()), &held)?;
    let vendor = ZipBundleReader.presets(&fs::read(golden_bundle())?);
    let name = vendor
        .ok()
        .and_then(|presets| presets.first().map(|preset| preset.name().to_string()));
    let twin = held.join(format!("{}.{PRESET_EXTENSION}", name.unwrap_or_default()));
    fs::write(twin, "{}").map(|()| system)
}

#[test]
fn cli_guard_replaces_only_when_told() -> io::Result<()> {
    let studio = scratch("guard-replace")?;
    let first = imported(&studio, &[]).and_then(|_| edited(&studio));

    let runs = [imported(&studio, &[]), imported(&studio, &["--replace"])];
    let ended: Vec<Output> = runs.into_iter().collect::<io::Result<_>>()?;

    let codes: Vec<Option<i32>> = ended.iter().map(|run| run.status.code()).collect();
    assert!(
        first.is_ok(),
        "the first import lands and is edited: {first:?}"
    );
    assert_eq!(
        codes,
        [Some(REFUSED), Some(DONE)],
        "refused until told to replace"
    );
    assert!(
        !standing(&studio).contains(EDITED),
        "then the import stands again"
    );
    Ok(())
}

#[test]
fn cli_guard_refuses_a_system_name() -> io::Result<()> {
    let studio = scratch("guard-system")?;
    let system = system_holding_the_name("guard-system-profiles")?;

    let ended = import(&golden_bundle(), &studio, &system).output()?;

    let said = String::from_utf8_lossy(&ended.stderr);
    assert_eq!(ended.status.code(), Some(REFUSED), "the import is refused");
    assert!(
        said.contains("system presets"),
        "for the name a system preset holds: {said}"
    );
    assert!(presets(&studio).is_empty(), "and nothing is written");
    Ok(())
}
