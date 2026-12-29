//! What the command's end-to-end tests share: the golden bundle, the fixture
//! system profiles, a scratch Studio directory, and the command itself.

use bfi_preset::PRESET_EXTENSION;
use bfi_studio::user_filament_dir;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "../../../bfi-studio/tests/support/mod.rs"]
mod studio;

const GOLDEN_BUNDLE: &str =
    "../../fixtures/golden/polymaker-ht-pla-pro-h2c/Polymaker-HT-PLA-Pro.bbsflmt";
const SCRATCH_PREFIX: &str = "bfi-cli";

pub fn golden_bundle() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN_BUNDLE)
}

/// The fixture copy of Studio's system profile directory.
pub fn system_profiles() -> PathBuf {
    studio::system_dir()
}

/// A fresh scratch directory, named for the case and this process.
pub fn scratch(case: &str) -> io::Result<PathBuf> {
    let name = format!("{SCRATCH_PREFIX}-{case}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Runs the import of one bundle into a Studio directory against a set of
/// system profiles, and answers with what the command said and how it ended.
pub fn import(bundle: &Path, studio: &Path, system: &Path) -> io::Result<Output> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bambu"));
    command.args(["import", "filament"]).arg(bundle);
    command.arg("--studio-dir").arg(studio);
    command.arg("--system-dir").arg(system).output()
}

/// The preset files standing where Studio keeps custom filaments.
pub fn presets(studio: &Path) -> Vec<PathBuf> {
    let read = fs::read_dir(user_filament_dir(studio));
    let entries = read.into_iter().flatten().flatten();
    let files = entries.map(|entry| entry.path());
    let mut presets: Vec<PathBuf> = files
        .filter(|path| {
            path.extension()
                .is_some_and(|kind| kind == PRESET_EXTENSION)
        })
        .collect();
    presets.sort();
    presets
}
