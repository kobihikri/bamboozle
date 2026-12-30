//! Removing a filament takes its preset and its `.info` out of Studio's
//! folder, and only when the tool's own record says the tool installed it.

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_studio::{removed, InstallRecord, INFO_EXTENSION};
use std::fs;
use std::path::{Path, PathBuf};

mod scratch;
use scratch::scratch;

const RECORD_FILE: &str = "installed.txt";
const TOOLS: &str = "Maker PLA @Bambu Lab H2C 0.4 nozzle";
const USERS: &str = "My own PLA @Bambu Lab H2C 0.4 nozzle";

/// A folder holding both filaments, each as a preset and its `.info`.
fn folder(case: &str) -> PathBuf {
    let dir = scratch(case);
    let cleared = fs::remove_dir_all(&dir);
    assert!(
        cleared.is_ok() || !dir.exists(),
        "the scratch folder is gone: {cleared:?}"
    );
    let made = fs::create_dir_all(&dir);
    let files = [TOOLS, USERS].into_iter().flat_map(files_of);
    let written: Vec<_> = files.map(|file| fs::write(dir.join(file), case)).collect();
    assert!(
        made.is_ok() && written.iter().all(Result::is_ok),
        "the folder is filled: {written:?}"
    );
    dir
}

/// The two files one filament is kept as, in the order a sorted folder lists them.
fn files_of(name: &str) -> [String; 2] {
    [INFO_EXTENSION, PRESET_EXTENSION].map(|extension| format!("{name}.{extension}"))
}

/// The files a folder holds, by name, the record aside.
fn held(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let names = entries.map(|entry| entry.file_name().to_string_lossy().into_owned());
    let mut names: Vec<String> = names.filter(|name| name != RECORD_FILE).collect();
    names.sort();
    names
}

#[test]
fn removal_of_installed_takes_the_filament_out() {
    let dir = folder("removal_of_installed_takes");
    let record = InstallRecord::at(&dir.join(RECORD_FILE));
    let noted = record.noting(TOOLS);

    let outcome = removed(&dir, &record, TOOLS);

    assert!(
        noted.is_ok() && outcome.is_ok(),
        "the tool's filament is removed: {outcome:?}"
    );
    assert_eq!(
        held(&dir),
        files_of(USERS),
        "the user's own filament stands, the tool's is gone"
    );
    assert!(record.names().is_empty(), "the record no longer names it");
}

#[test]
fn removal_of_installed_refuses_the_users_own() {
    let dir = folder("removal_of_installed_refuses");
    let record = InstallRecord::at(&dir.join(RECORD_FILE));
    let before = held(&dir);

    let outcome = removed(&dir, &record, USERS);

    assert!(
        outcome.is_err(),
        "a filament the record does not name is refused"
    );
    assert_eq!(held(&dir), before, "and every file stands");
}
