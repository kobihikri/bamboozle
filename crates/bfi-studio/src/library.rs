//! The resolve stage made real: a preset's ancestry read from the system
//! profiles Studio keeps on disk.
//!
//! The profile files are indexed once by file name, a walk linear in the
//! files under the directory; each ancestor is then one lookup and one read,
//! so resolving a chain is linear in its length.

use bfi_preset::ports::ProfileLibrary;
use bfi_preset::{preset_from_json, Preset, INCLUDE_KEY, INHERITS_KEY, PRESET_EXTENSION};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Where Studio's own filament profiles sit under its system directory.
const SYSTEM_FILAMENTS: &str = "BBL/filament";

/// Studio's own filament profiles, found by preset name.
pub struct SystemProfileLibrary {
    files: BTreeMap<String, PathBuf>,
}

impl SystemProfileLibrary {
    /// The library over one system profile directory.
    pub fn open(system_dir: &Path) -> Self {
        let mut files = BTreeMap::new();
        index(&system_dir.join(SYSTEM_FILAMENTS), &mut files);
        Self { files }
    }

    /// Everything a preset draws on, nearest first: each source, then that
    /// source's own ancestry. A source already listed is not listed again.
    fn gather(&self, owner: &Preset, found: &mut Vec<Preset>) {
        for name in sources(owner) {
            let listed = found.iter().any(|ancestor| ancestor.name() == name);
            let fresh = (!listed).then(|| self.load(&name)).flatten();
            fresh.into_iter().for_each(|source| {
                found.push(source.clone());
                self.gather(&source, found);
            });
        }
    }

    /// The system profile of this name, when the directory holds one that reads.
    fn load(&self, name: &str) -> Option<Preset> {
        let bytes = fs::read(self.files.get(name)?).ok()?;
        preset_from_json(&bytes).ok()
    }
}

impl ProfileLibrary for SystemProfileLibrary {
    fn chain(&self, preset: &Preset) -> Vec<Preset> {
        let mut found = Vec::new();
        self.gather(preset, &mut found);
        found
    }
}

/// The names a preset draws on, nearest first: its include templates, the
/// last named being the last merged, then the parent they are merged over.
fn sources(owner: &Preset) -> Vec<String> {
    let includes = owner.value(INCLUDE_KEY).unwrap_or_default().iter().rev();
    let parent = owner.text(INHERITS_KEY).map(str::to_string);
    includes.cloned().chain(parent).collect()
}

/// Every profile file under a directory, by the name its file carries.
fn index(dir: &Path, files: &mut BTreeMap<String, PathBuf>) {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries.for_each(|entry| place(entry.path(), files));
}

fn place(path: PathBuf, files: &mut BTreeMap<String, PathBuf>) {
    if path.is_dir() {
        return index(&path, files);
    }
    let named = profile_name(&path);
    named
        .into_iter()
        .for_each(|name| drop(files.insert(name, path.clone())));
}

/// The preset name a profile file carries, when the file is one.
fn profile_name(path: &Path) -> Option<String> {
    let is_profile = path
        .extension()
        .is_some_and(|extension| extension == PRESET_EXTENSION);
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    stem.filter(|_| is_profile).map(str::to_string)
}
