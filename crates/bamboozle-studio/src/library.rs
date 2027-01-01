//! The resolve stage made real: a preset's ancestry read from the system
//! profiles Studio keeps on disk.
//!
//! The profile files are indexed once by file name, a walk linear in the
//! files under the directory; each ancestor is then one lookup and one read,
//! so resolving a chain is linear in its length.

use bamboozle_preset::{json_text, preset_from_json, Preset, Refusal};
use bamboozle_preset::{INCLUDE_KEY, INHERITS_KEY, PRESET_EXTENSION, PRINTERS_KEY, VERSION_KEY};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Where Studio's own filament profiles sit under its system directory, and
/// the file beside them that describes the set and states its version.
const SYSTEM_FILAMENTS: &str = "BBL/filament";
pub(crate) const PROFILE_SET: &str = "BBL.json";
/// The version a profile set is given when its description states none.
const UNSTATED: &str = "unstated";
/// Why a preset's ancestry is refused.
const NOT_HELD: &str = "is not among Studio's system profiles, version";
const NOT_READ: &str = "is a system profile that does not read";

/// Studio's own filament profiles, found by preset name.
pub struct SystemProfileLibrary {
    files: BTreeMap<String, PathBuf>,
    version: String,
}

impl SystemProfileLibrary {
    /// The library over one system profile directory.
    pub fn open(system_dir: &Path) -> Self {
        let mut files = BTreeMap::new();
        index(&system_dir.join(SYSTEM_FILAMENTS), &mut files);
        let described = fs::read(system_dir.join(PROFILE_SET)).ok();
        let stated = described.and_then(|bytes| json_text(&bytes, VERSION_KEY));
        let version = stated.unwrap_or_else(|| UNSTATED.to_string());
        Self { files, version }
    }

    /// The name of every system profile the set holds.
    pub fn names(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    /// Every system profile whose name begins so, with the printers its file
    /// lists; one that does not read is passed over.
    pub fn listing(&self, begins: &str) -> Vec<(String, Vec<String>)> {
        let named = self.names().into_iter();
        let named = named.filter(|name| name.starts_with(begins));
        let listed = named.filter_map(|name| {
            let profile = self.load(&name).ok()?;
            let printers = profile.value(PRINTERS_KEY).unwrap_or_default();
            Some((name, printers.to_vec()))
        });
        listed.collect()
    }

    /// A preset's ancestry, nearest first, or the refusal of the profile it
    /// lacks: its parent and all the parent draws on. The templates the preset
    /// names itself must be held, and are not followed: Studio follows them for
    /// system profiles only.
    pub fn resolve(&self, preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        let mut found = Vec::new();
        let own = preset.value(INCLUDE_KEY).unwrap_or_default();
        own.iter().try_for_each(|name| self.load(name).map(drop))?;
        let mut parent = preset.text(INHERITS_KEY).into_iter();
        parent.try_for_each(|name| self.follow(name, &mut found))?;
        Ok(found)
    }

    /// Everything a preset draws on, nearest first: each source, then that
    /// source's own ancestry.
    fn gather(&self, owner: &Preset, found: &mut Vec<Preset>) -> Result<(), Refusal> {
        let names = sources(owner);
        names.iter().try_for_each(|name| self.follow(name, found))
    }

    /// One source and its ancestry; a source already listed is not listed again.
    fn follow(&self, name: &str, found: &mut Vec<Preset>) -> Result<(), Refusal> {
        if found.iter().any(|ancestor| ancestor.name() == name) {
            return Ok(());
        }
        let source = self.load(name)?;
        found.push(source.clone());
        self.gather(&source, found)
    }

    /// The system profile of this name, refused when the set holds none that reads.
    fn load(&self, name: &str) -> Result<Preset, Refusal> {
        let not_held = || Refusal::of(name, &format!("{NOT_HELD} {}", self.version));
        let path = self.files.get(name).ok_or_else(not_held)?;
        let bytes = fs::read(path).unwrap_or_default();
        let read = preset_from_json(&bytes);
        read.map_err(|cause| Refusal::of(name, &format!("{NOT_READ}: {cause}")))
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
