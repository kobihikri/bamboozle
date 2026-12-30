//! A custom filament written into Studio's folder: the preset and its
//! `.info`, each through a temporary file and a rename, so Studio never
//! reads a half-written file.
//!
//! Both files are staged before either is placed, and the `.info` is placed
//! first: alone it names no preset, while a preset alone would be taken for
//! one the cloud has never seen.

use crate::collision::{other_refusal, standing_preset, system_refusal, twin_refusal};
use crate::info::INFO_EXTENSION;
use bamboozle_preset::{preset_to_json, Preset, Refusal, PRESET_EXTENSION};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What a staged file's name ends with until it is placed.
const STAGED_MARK: &str = ".staged";
/// What an install the disk refused reads as.
const NOT_INSTALLED: &str = "was not installed";

/// A finished file moved to its path in one step, over whatever stands there.
fn renamed_over(staged: &Path, target: &Path) -> io::Result<()> {
    fs::rename(staged, target)
}

/// Writes presets into one folder, placing each finished file by a strategy
/// the platform chooses.
pub struct FolderInstaller {
    dir: PathBuf,
    place: fn(&Path, &Path) -> io::Result<()>,
    reserved: Vec<String>,
    replace: bool,
}

impl FolderInstaller {
    /// An installer into this folder that places a file by renaming over
    /// whatever stands at its path.
    pub fn into(dir: &Path) -> Self {
        Self::placing(dir, renamed_over)
    }

    /// An installer into this folder that places a finished file its own way.
    pub fn placing(dir: &Path, place: fn(&Path, &Path) -> io::Result<()>) -> Self {
        Self {
            dir: dir.to_path_buf(),
            place,
            reserved: Vec::new(),
            replace: false,
        }
    }

    /// The same installer refusing every name a system preset holds.
    pub fn reserving(self, system_names: &[String]) -> Self {
        let reserved = system_names.to_vec();
        Self { reserved, ..self }
    }

    /// The same installer told that a different standalone preset of the
    /// same name is to be replaced.
    pub fn replacing(self) -> Self {
        let replace = true;
        Self { replace, ..self }
    }

    /// Whether this very preset already stands, so nothing is left to do;
    /// a name something else holds is refused.
    fn settled(&self, name: &str, json: &str) -> Result<bool, Refusal> {
        let system = system_refusal(&self.reserved, name);
        let taken = system.or_else(|| twin_refusal(&self.dir, name));
        taken.map_or(Ok(()), Err)?;
        let standing = standing_preset(&self.dir, name);
        let same = standing.as_deref() == Some(json);
        let free = same || standing.is_none() || self.replace;
        free.then_some(same).ok_or_else(|| other_refusal(name))
    }

    /// Writes the preset and its `.info`, or says why nothing was installed.
    pub fn install(&self, preset: &Preset, info: &str) -> Result<(), Refusal> {
        let name = preset.name();
        let json = preset_to_json(preset).map_err(|reason| Refusal::of(name, &reason))?;
        let settled = self.settled(name, &json)?;
        let files = [(INFO_EXTENSION, info), (PRESET_EXTENSION, json.as_str())];
        let pending = files.len() * usize::from(!settled);
        let outcome = self.written(name, &files[..pending]);
        files
            .iter()
            .for_each(|(extension, _)| self.sweep(name, extension));
        outcome.map_err(|error| Refusal::of(name, &format!("{NOT_INSTALLED}: {error}")))
    }

    /// Stages every file, then places every file.
    fn written(&self, name: &str, files: &[(&str, &str)]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let mut staged = files.iter().map(|(extension, text)| {
            let at = self.staged(name, extension);
            fs::write(&at, text).map(|()| at)
        });
        let staged: Vec<PathBuf> = staged.by_ref().collect::<io::Result<_>>()?;
        let targets = files
            .iter()
            .map(|(extension, _)| self.target(name, extension));
        let mut placed = staged
            .iter()
            .zip(targets)
            .map(|(at, to)| (self.place)(at, &to));
        placed.try_for_each(|outcome| outcome)
    }

    fn target(&self, name: &str, extension: &str) -> PathBuf {
        self.dir.join(format!("{name}.{extension}"))
    }

    fn staged(&self, name: &str, extension: &str) -> PathBuf {
        let mut path = self.target(name, extension).into_os_string();
        path.push(STAGED_MARK);
        PathBuf::from(path)
    }

    /// Removes a staged file that was never placed; one that was placed is
    /// no longer there to remove, which is no failure.
    fn sweep(&self, name: &str, extension: &str) {
        let left = self.staged(name, extension);
        if left.exists() {
            drop(fs::remove_file(left));
        }
    }
}
