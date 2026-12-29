//! The folder a custom filament is installed into is read from Studio's own
//! configuration: the logged-in user's preset folder, or the folder Studio
//! uses when nobody is logged in.

use bfi_studio::{
    logged_in_folder, user_filament_dir, APP_SECTION, CONFIGURATION, NOBODY_FOLDER,
    PRESET_FOLDER_KEY,
};
use std::fs;
use std::path::{Path, PathBuf};

const LOGGED_IN_CASE: &str = "install_locates_logged_in";
const LOGGED_OUT_CASE: &str = "install_locates_logged_out";
const NEVER_RUN_CASE: &str = "install_locates_never_run";
const USER_FOLDER: &str = "1234509876";
const NO_FOLDER: &str = "";
const USER_FILAMENTS: &str = "user/1234509876/filament/base";
const SCRATCH_REFUSED: &str = "the scratch data directory was not written";

fn scratch(case: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(case)
}

/// A scratch Studio data directory whose configuration names this folder.
fn configured(case: &str, folder: &str) -> PathBuf {
    let data_dir = scratch(case);
    let stated = format!("{{\"{APP_SECTION}\": {{\"{PRESET_FOLDER_KEY}\": \"{folder}\"}}}}");
    let written = fs::create_dir_all(&data_dir)
        .and_then(|()| fs::write(data_dir.join(CONFIGURATION), stated));
    assert!(written.is_ok(), "{SCRATCH_REFUSED}: {written:?}");
    data_dir
}

fn located(data_dir: &Path) -> PathBuf {
    let found = user_filament_dir(data_dir);
    let within = found.strip_prefix(data_dir).unwrap_or(&found);
    within.to_path_buf()
}

fn filaments_of(folder: &str) -> PathBuf {
    PathBuf::from(USER_FILAMENTS.replace(USER_FOLDER, folder))
}

#[test]
fn install_locates_logged_in_folder() {
    let data_dir = configured(LOGGED_IN_CASE, USER_FOLDER);

    assert_eq!(
        logged_in_folder(&data_dir).as_deref(),
        Some(USER_FOLDER),
        "the user is read"
    );
    assert_eq!(
        located(&data_dir),
        filaments_of(USER_FOLDER),
        "under the user's own folder"
    );
}

#[test]
fn install_locates_default_folder() {
    let logged_out = configured(LOGGED_OUT_CASE, NO_FOLDER);
    let nobody = filaments_of(NOBODY_FOLDER);

    assert_eq!(
        logged_in_folder(&logged_out),
        None,
        "an empty folder names nobody"
    );
    assert_eq!(located(&logged_out), nobody, "logged out");
    assert_eq!(
        located(&scratch(NEVER_RUN_CASE)),
        nobody,
        "no configuration at all"
    );
}
