//! A name something else already holds is refused by name, and importing
//! the same preset twice changes nothing the second time.

use bamboozle_preset::{Preset, Refusal, NAME_KEY, PRESET_EXTENSION};
use bamboozle_studio::{new_info, user_filament_dir, FolderInstaller, INFO_EXTENSION};
use std::fs;
use std::path::{Path, PathBuf};

mod scratch;
use scratch::scratch;

const TWIN_CASE: &str = "install_collision_twin";
const SYSTEM_CASE: &str = "install_collision_system";
const REPEAT_CASE: &str = "install_collision_repeat";
const TAKEN: &str = "Shelf PETG @Shelf printer 0.4 nozzle";
const UNTAKEN: &str = "Shelf PETG @Other printer 0.4 nozzle";
const VENDOR_IMPORT: &str = "{\"inherits\": \"Generic PETG\"}";
const SYNCED_INFO: &str = "setting_id = PFUS0123456789abcd\n";
const CHANGED_KEY: &str = "bench_note";
const CHANGED_VALUE: &str = "dried";
const STAMP: u64 = 1_700_000_500;

/// The folder inheriting presets stand in and, inside it, the folder
/// standalone ones do, both under a cleared scratch data directory.
fn folders(case: &str) -> (PathBuf, PathBuf) {
    let data_dir = scratch(case);
    let base = user_filament_dir(&data_dir);
    let filament = base.parent().map(Path::to_path_buf).unwrap_or_default();
    let cleared = fs::remove_dir_all(&data_dir).or(Ok(()));
    let made = cleared.and_then(|()| fs::create_dir_all(&filament));
    assert!(made.is_ok(), "the scratch folder is cleared: {made:?}");
    (filament, base)
}

fn preset(name: &str) -> Preset {
    Preset::named(name).with_text(NAME_KEY, name)
}

fn file(dir: &Path, extension: &str) -> PathBuf {
    dir.join(format!("{TAKEN}.{extension}"))
}

fn install(installer: &FolderInstaller, preset: &Preset) -> Result<(), Refusal> {
    installer.install(preset, &new_info(None, STAMP))
}

#[test]
fn install_collision_refuses_inheriting_twin() {
    let (filament, base) = folders(TWIN_CASE);
    let twin = fs::write(file(&filament, PRESET_EXTENSION), VENDOR_IMPORT);
    let installer = FolderInstaller::into(&base);

    let refused = install(&installer, &preset(TAKEN));
    let beside = install(&installer, &preset(UNTAKEN));

    assert!(twin.is_ok(), "the ordinary import stands: {twin:?}");
    let named = refused.err().map(|refusal| refusal.entry().to_string());
    assert_eq!(
        named.as_deref(),
        Some(TAKEN),
        "refused by the name it would shadow"
    );
    assert!(
        !file(&base, PRESET_EXTENSION).exists(),
        "no twin of the twin is written"
    );
    assert_eq!(beside, Ok(()), "a name with no twin is installed");
}

#[test]
fn install_collision_refuses_system_name() {
    let (_, base) = folders(SYSTEM_CASE);
    let installer = FolderInstaller::into(&base).reserving(&[TAKEN.to_string()]);

    let refused = install(&installer, &preset(TAKEN));
    let free = install(&installer, &preset(UNTAKEN));

    assert!(refused.is_err(), "a system preset's name is refused");
    assert!(
        !file(&base, PRESET_EXTENSION).exists(),
        "the system name is left alone"
    );
    assert_eq!(free, Ok(()), "a name no system preset holds is installed");
}

#[test]
fn install_collision_same_bytes_is_noop() {
    let (_, base) = folders(REPEAT_CASE);
    let installer = FolderInstaller::into(&base);
    let first = install(&installer, &preset(TAKEN));
    let synced = fs::write(file(&base, INFO_EXTENSION), SYNCED_INFO);

    let again = install(&installer, &preset(TAKEN));
    let changed = preset(TAKEN).with_text(CHANGED_KEY, CHANGED_VALUE);
    let other = install(&installer, &changed);

    let calm = first.is_ok() && synced.is_ok() && again.is_ok();
    let info = fs::read_to_string(file(&base, INFO_EXTENSION)).ok();
    assert!(calm, "twice is no refusal");
    assert_eq!(info.as_deref(), Some(SYNCED_INFO), "nothing rewritten");
    assert!(other.is_err(), "a different preset is not written over it");
}
