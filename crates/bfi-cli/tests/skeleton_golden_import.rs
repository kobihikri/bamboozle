//! The command end to end over stub stages: the golden bundle leaves a preset
//! file in a scratch Studio directory, and a bundle that is not there is refused.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const GOLDEN_BUNDLE: &str =
    "../../fixtures/golden/polymaker-ht-pla-pro-h2c/Polymaker-HT-PLA-Pro.bbsflmt";
const ABSENT_BUNDLE: &str = "no-such-bundle.bbsflmt";
/// Where a custom filament stands under Studio's data directory.
const BASE_UNDER_STUDIO: &str = "user/default/filament/base";
const PRESET_SUFFIX: &str = ".json";
const SCRATCH_PREFIX: &str = "bfi-skeleton";
const REFUSED: i32 = 1;

/// A fresh scratch Studio directory, named for the case and this process.
fn scratch(case: &str) -> io::Result<PathBuf> {
    let name = format!("{SCRATCH_PREFIX}-{case}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn import(bundle: &Path, studio: &Path) -> io::Result<ExitStatus> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bambu"));
    command.args(["import", "filament"]).arg(bundle);
    command.arg("--studio-dir").arg(studio).status()
}

/// The preset files standing where Studio keeps custom filaments.
fn presets(studio: &Path) -> Vec<PathBuf> {
    let read = fs::read_dir(studio.join(BASE_UNDER_STUDIO))
        .into_iter()
        .flatten()
        .flatten();
    let files = read.map(|entry| entry.path());
    files
        .filter(|path| path.to_string_lossy().ends_with(PRESET_SUFFIX))
        .collect()
}

#[test]
fn skeleton_golden_import_writes_a_preset() -> io::Result<()> {
    let studio = scratch("writes")?;
    let bundle = Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN_BUNDLE);

    let status = import(&bundle, &studio)?;

    assert!(status.success(), "the import of the golden bundle exits 0");
    assert!(
        !presets(&studio).is_empty(),
        "a preset file stands under filament/base"
    );
    Ok(())
}

#[test]
fn skeleton_golden_import_refuses_a_missing_bundle() -> io::Result<()> {
    let studio = scratch("refuses")?;

    let status = import(Path::new(ABSENT_BUNDLE), &studio)?;

    assert_eq!(
        status.code(),
        Some(REFUSED),
        "a bundle that is not there is refused"
    );
    assert!(
        presets(&studio).is_empty(),
        "a refused import writes nothing"
    );
    Ok(())
}
