//! Where Studio keeps a user's own filaments, read from Studio's own
//! configuration: under the logged-in user's preset folder, or under the
//! folder Studio uses when nobody is logged in.

use bamboozle_preset::json_text_within;
use std::fs;
use std::path::{Path, PathBuf};

/// Studio's configuration file in its data directory, and where it names
/// the preset folder of the user logged in.
/// Contract: docs/contracts/studio-locator.md
pub const CONFIGURATION: &str = "BambuStudio.conf";
pub const APP_SECTION: &str = "app";
pub const PRESET_FOLDER_KEY: &str = "preset_folder";
/// The preset folder Studio uses while nobody is logged in.
pub const NOBODY_FOLDER: &str = "default";
/// The kind of preset a filament is, as Studio names its folder.
pub const FILAMENT_KIND: &str = "filament";
/// The folder every user's presets stand under, and the one, inside a kind,
/// that holds the presets with no parent.
const USER_DIR: &str = "user";
const STANDALONE_DIR: &str = "base";

/// The preset folder of the user logged in, or nothing when nobody is.
pub fn logged_in_folder(data_dir: &Path) -> Option<String> {
    let stated = fs::read(data_dir.join(CONFIGURATION)).ok()?;
    let folder = json_text_within(&stated, APP_SECTION, PRESET_FOLDER_KEY)?;
    Some(folder).filter(|named| !named.is_empty())
}

/// The directory a custom filament is installed into.
pub fn user_filament_dir(data_dir: &Path) -> PathBuf {
    let logged_in = logged_in_folder(data_dir);
    let folder = logged_in.unwrap_or_else(|| NOBODY_FOLDER.to_string());
    let parts = [USER_DIR, folder.as_str(), FILAMENT_KIND, STANDALONE_DIR];
    parts
        .iter()
        .fold(data_dir.to_path_buf(), |dir, part| dir.join(part))
}
