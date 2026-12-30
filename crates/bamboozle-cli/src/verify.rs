//! Verification: the presets an import of the bundle would write now, held
//! against the files that stand. It is the import's own pipeline with a
//! check standing where the installer does, so it writes nothing.

use crate::args::Asked;
use crate::journal::{preset_path, JsonLines};
use crate::pipeline::{bundle_bytes, StudioStages};
use bamboozle_preset::ports::{import, Installer, Journal, Stages};
use bamboozle_preset::{preset_from_json, Preset, Refusal, StudioFlattener, SETTING_ID_KEY};
use bamboozle_studio::INFO_EXTENSION;
use std::fs;
use std::path::{Path, PathBuf};

/// What a verified preset's journal row says was decided.
const VERIFIED: &str = "verified";
/// Why a verification fails.
const GONE: &str = "its file no longer stands";
const UNREADABLE: &str = "its file no longer reads as a preset";
const CHANGED: &str = "no longer holds the value the import wrote for";
const UNSYNCED: &str = "the cloud has assigned it no";

/// The check that stands where the installer does: each preset must stand
/// in this folder as it would be written, cloud-registered when demanded.
pub struct Check<'a> {
    dir: PathBuf,
    synced: bool,
    journal: &'a JsonLines,
}

/// Verifies what an earlier import of the same bundle wrote, answering the
/// presets that stand as written or the first that does not.
pub fn verified(asked: &Asked, journal: &JsonLines) -> Result<Vec<Preset>, Refusal> {
    let bytes = bundle_bytes(asked)?;
    let studio = StudioStages::of(asked, journal);
    let dir = studio.dir().to_path_buf();
    let synced = asked.synced;
    let check = Check {
        dir,
        synced,
        journal,
    };
    let flattener = &StudioFlattener;
    let stages: Stages<'_> = (&studio, &studio, flattener, &studio, &check, &check);
    import(&stages, &bytes)
}

impl Check<'_> {
    /// The preset as it stands on disk.
    fn standing(&self, file: &Path, name: &str) -> Result<Preset, Refusal> {
        let read = fs::read(file).map_err(|_| Refusal::of(name, GONE))?;
        preset_from_json(&read).map_err(|_| Refusal::of(name, UNREADABLE))
    }

    /// The cloud's setting id in the `.info` beside a preset, when demanded.
    fn registered(&self, file: &Path, name: &str) -> Result<(), Refusal> {
        let info = fs::read_to_string(file.with_extension(INFO_EXTENSION));
        let stated = format!("{SETTING_ID_KEY} = ");
        let info = info.unwrap_or_default();
        let ids = info.lines().filter_map(|line| line.strip_prefix(&stated));
        let assigned = ids.into_iter().any(|id| !id.trim().is_empty());
        let lacking = Refusal::of(name, &format!("{UNSYNCED} {SETTING_ID_KEY}"));
        (assigned || !self.synced).then_some(()).ok_or(lacking)
    }
}

/// The first key whose value no longer stands as the import wrote it.
fn changed<'a>(written: &'a Preset, stands: &Preset) -> Option<&'a str> {
    written
        .keys()
        .find(|key| written.value(key) != stands.value(key))
}

impl Installer for Check<'_> {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        let name = identified.name();
        let file = preset_path(&self.dir, identified);
        let stands = self.standing(&file, name)?;
        let moved = changed(identified, &stands);
        let refused = moved.map(|key| Refusal::of(name, &format!("{CHANGED} {key}")));
        refused.map_or(Ok(()), Err)?;
        self.registered(&file, name)
    }
}

impl Journal for Check<'_> {
    fn record(&self, _stage: &str, preset: &Preset) {
        println!("{VERIFIED}: {}", preset.name());
        let file = preset_path(&self.dir, preset);
        self.journal.placed(VERIFIED, &file);
    }
}
