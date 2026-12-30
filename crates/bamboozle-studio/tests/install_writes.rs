//! An install leaves the preset and its `.info` in the folder and nothing
//! else; an install that cannot place its files leaves the folder as it was.

use bamboozle_preset::{preset_to_json, Preset, NAME_KEY, PRESET_EXTENSION};
use bamboozle_studio::{new_info, FolderInstaller, INFO_EXTENSION};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

mod scratch;
use scratch::scratch;

const WRITTEN_CASE: &str = "install_writes_both";
const TIDY_CASE: &str = "install_writes_tidy";
const INTERRUPTED_CASE: &str = "install_writes_interrupted";
const PRESET_NAME: &str = "Bench PLA @Bench printer 0.4 nozzle";
const OWNER: &str = "4455667788";
const STAMP: u64 = 1_700_000_000;
const NEW_INFO: &str =
    "sync_info = \nuser_id = 4455667788\nsetting_id = \nbase_id = \nupdated_time = 1700000000\n";
const PLACEMENT_REFUSED: &str = "the disk would not take the file";

/// An empty scratch folder for one case.
fn empty_folder(case: &str) -> PathBuf {
    let dir = scratch(case);
    let absent = fs::remove_dir_all(&dir).or(Ok::<(), io::Error>(()));
    let cleared = absent.and_then(|()| fs::create_dir_all(&dir));
    assert!(
        cleared.is_ok(),
        "the scratch folder is cleared: {cleared:?}"
    );
    dir
}

fn preset() -> Preset {
    Preset::named(PRESET_NAME).with_text(NAME_KEY, PRESET_NAME)
}

fn held(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn refusing(_staged: &Path, _target: &Path) -> io::Result<()> {
    Err(io::Error::other(PLACEMENT_REFUSED))
}

#[test]
fn install_writes_preset_and_info() {
    let dir = empty_folder(WRITTEN_CASE);

    let installed = FolderInstaller::into(&dir).install(&preset(), &new_info(Some(OWNER), STAMP));

    assert_eq!(installed, Ok(()), "the install is not refused");
    let read = |extension: &str| fs::read_to_string(dir.join(format!("{PRESET_NAME}.{extension}")));
    assert_eq!(
        read(PRESET_EXTENSION).ok(),
        preset_to_json(&preset()).ok(),
        "the preset stands"
    );
    assert_eq!(
        read(INFO_EXTENSION).ok().as_deref(),
        Some(NEW_INFO),
        "its .info stands beside it"
    );
}

#[test]
fn install_writes_atomically() {
    let tidy = empty_folder(TIDY_CASE);
    let interrupted = empty_folder(INTERRUPTED_CASE);
    let info = new_info(None, STAMP);

    let placed = FolderInstaller::into(&tidy).install(&preset(), &info);
    let refused = FolderInstaller::placing(&interrupted, refusing).install(&preset(), &info);

    let finished = [INFO_EXTENSION, PRESET_EXTENSION].map(|end| format!("{PRESET_NAME}.{end}"));
    assert_eq!(
        (placed, held(&tidy)),
        (Ok(()), finished.to_vec()),
        "no temporary file stays"
    );
    assert!(
        refused.is_err(),
        "an install that places nothing is refused"
    );
    assert_eq!(
        held(&interrupted),
        Vec::<String>::new(),
        "the folder is as it was"
    );
}
