//! What already holds a custom filament's name: a system preset, a user
//! preset that inherits from one, or a standalone preset in the same folder.

use bamboozle_preset::{Refusal, PRESET_EXTENSION};
use std::fs;
use std::path::{Path, PathBuf};

/// What each refusal reads as.
const SYSTEM_NAME: &str = "is the name of one of Studio's system presets";
const INHERITING_TWIN: &str =
    "is already a user preset that inherits from a system preset; remove it in Studio first";
const OTHER_STANDALONE: &str =
    "is already a different custom filament; replacing it has to be stated";

/// Why a name a system preset holds is refused, or nothing when none holds it.
pub fn system_refusal(reserved: &[String], name: &str) -> Option<Refusal> {
    let held = reserved.iter().any(|system| system == name);
    held.then(|| Refusal::of(name, SYSTEM_NAME))
}

/// Why a name an inheriting user preset holds is refused, or nothing when
/// none stands beside the standalone folder.
pub fn twin_refusal(dir: &Path, name: &str) -> Option<Refusal> {
    let beside = dir.parent().map(|kind| preset_file(kind, name));
    let held = beside.is_some_and(|twin| twin.exists());
    held.then(|| Refusal::of(name, INHERITING_TWIN))
}

/// The standalone preset already standing under this name, as it was written.
pub fn standing_preset(dir: &Path, name: &str) -> Option<String> {
    fs::read_to_string(preset_file(dir, name)).ok()
}

/// Why a different standalone preset of the same name is not overwritten.
pub fn other_refusal(name: &str) -> Refusal {
    Refusal::of(name, OTHER_STANDALONE)
}

/// Where a preset of this name stands in a folder.
pub fn preset_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.{PRESET_EXTENSION}"))
}
