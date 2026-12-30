//! Studio's own folder, as the run's preset writer. A preset is placed as
//! the standalone file Studio itself would write, beside its info file,
//! whole or not at all, and noted in the tool's own record, which alone
//! decides what a removal may take.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bamboozle_preset::{Preset as Stored, Refusal as Cause};
use bamboozle_run::{Answer, Change, Files, Plan, Preset, PresetWriter, Refusal, Studio};

use crate::collision::preset_file;
use crate::info::{new_info, replacing_info, INFO_EXTENSION};
use crate::install::FolderInstaller;
use crate::library::SystemProfileLibrary;
use crate::locate::logged_in_folder;
use crate::record::InstallRecord;
use crate::removal::removed;
use crate::standalone::standalone;

/// A preset and its info file.
const PAIR: usize = 2;
const NOTHING: u64 = 0;
/// What each refusal of an addition reads as.
const USERS_OWN: &str =
    "is already a filament of your own in Studio, not one this tool installed, so it is left as it is";
const NOT_NOTED: &str = "was installed, but could not be noted as this tool's";

/// The user's filament folder of one Studio, written as Studio writes it.
/// Contract: docs/contracts/preset-writer.md
pub struct FolderWriter {
    pub(crate) system: PathBuf,
    pub(crate) record: InstallRecord,
    place: Option<fn(&Path, &Path) -> io::Result<()>>,
}

/// Where a preset and its info file stand in a folder.
pub fn pair(dir: &Path, name: &str) -> [PathBuf; PAIR] {
    let preset = preset_file(dir, name);
    let info = preset.with_extension(INFO_EXTENSION);
    [preset, info]
}

/// The info file a preset is written beside: a later stamp of the one
/// standing, or a new one for the user logged in.
pub fn info(studio: &Studio, standing: Option<String>) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map(|since| since.as_secs()).unwrap_or_default();
    let later = standing.map(|standing| replacing_info(&standing, now));
    later.unwrap_or_else(|| new_info(logged_in_folder(&studio.data).as_deref(), now))
}

/// The files a write touched: each that stood is changed, each that did
/// not is created.
pub fn touched(pair: [PathBuf; PAIR], stood: [bool; PAIR]) -> Files {
    let each = pair.into_iter().zip(stood);
    let (changed, created): (Vec<_>, Vec<_>) = each.partition(|(_, stood)| *stood);
    let paths = |files: Vec<(PathBuf, bool)>| files.into_iter().map(|(file, _)| file).collect();
    let (created, changed) = (paths(created), paths(changed));
    let removed = Vec::new();
    Files {
        created,
        changed,
        removed,
    }
}

impl FolderWriter {
    /// The writer that draws on these system presets and keeps the tool's
    /// record of what it installed in this file.
    pub fn keeping(system: &Path, record: &Path) -> Self {
        let (system, record) = (system.to_path_buf(), InstallRecord::at(record));
        let place = None;
        Self {
            system,
            record,
            place,
        }
    }

    /// The same writer placing each finished file its own way.
    pub fn placing(self, place: fn(&Path, &Path) -> io::Result<()>) -> Self {
        let place = Some(place);
        Self { place, ..self }
    }

    /// Refuses a name a preset of the user's own holds: one that stands
    /// and the tool's record does not name.
    pub(crate) fn free(&self, name: &str, stands: bool) -> Result<(), Cause> {
        let ours = self.record.names().iter().any(|noted| noted == name);
        let free = ours || !stands;
        free.then_some(()).ok_or_else(|| Cause::of(name, USERS_OWN))
    }

    /// Writes one preset and its info file, unless it stands already.
    fn added(&self, studio: &Studio, preset: &Preset) -> Result<(Files, u64), Cause> {
        let library = SystemProfileLibrary::open(&self.system);
        let made = standalone(&library, studio, preset)?;
        let standing = fs::read_to_string(preset_file(&studio.filaments, &preset.name)).ok();
        self.free(&preset.name, standing.is_some())?;
        let (_, json) = &made;
        if standing.as_ref() == Some(json) {
            return Ok((Files::default(), NOTHING));
        }
        self.placed(&library, studio, &made)
    }

    /// Places a preset over whatever of the tool's stands, every system
    /// name refused, and notes it in the record.
    fn placed(
        &self,
        library: &SystemProfileLibrary,
        studio: &Studio,
        (preset, json): &(Stored, String),
    ) -> Result<(Files, u64), Cause> {
        let (dir, name) = (studio.filaments.as_path(), preset.name());
        let pair = pair(dir, name);
        let [_, beside] = &pair;
        let stood = pair.each_ref().map(|file| file.exists());
        let info = info(studio, fs::read_to_string(beside).ok());
        let chosen = self.place.map(|place| FolderInstaller::placing(dir, place));
        let installer = chosen.unwrap_or_else(|| FolderInstaller::into(dir));
        let guarded = installer.reserving(&library.names()).replacing();
        guarded.install(preset, &info)?;
        let noted = self.record.noting(name);
        noted.map_err(|error| Cause::of(name, &format!("{NOT_NOTED}: {error}")))?;
        let bytes = u64::try_from(json.len() + info.len()).unwrap_or(u64::MAX);
        Ok((touched(pair, stood), bytes))
    }

    /// Removes one preset the tool installed, with its info file.
    fn taken(&self, studio: &Studio, name: &str) -> Result<(Files, u64), Cause> {
        let stood = pair(&studio.filaments, name).into_iter();
        let stood: Vec<PathBuf> = stood.filter(|file| file.exists()).collect();
        removed(&studio.filaments, &self.record, name)?;
        let files = Files {
            removed: stood,
            ..Files::default()
        };
        Ok((files, NOTHING))
    }

    /// Whether the folder is as one change leaves it: the very preset an
    /// addition would write now, or neither file of a removal.
    fn holds(&self, studio: &Studio, change: &Change) -> bool {
        let library = SystemProfileLibrary::open(&self.system);
        let json = |preset| {
            standalone(&library, studio, preset)
                .ok()
                .map(|(_, json)| json)
        };
        let standing = |name| fs::read_to_string(preset_file(&studio.filaments, name)).ok();
        let absent = |name| {
            !pair(&studio.filaments, name)
                .iter()
                .any(|file| file.exists())
        };
        match change {
            Change::Add(preset) => {
                json(preset).is_some_and(|json| Some(json) == standing(&preset.name))
            }
            Change::Remove(name) => absent(name),
        }
    }
}

impl PresetWriter for FolderWriter {
    fn apply(&self, studio: &Studio, change: &Change) -> Answer<Files> {
        let done = match change {
            Change::Add(preset) => self.added(studio, preset),
            Change::Remove(name) => self.taken(studio, name),
        };
        let (reasons, way_on) = (done.map_err(|cause| cause.to_string()), None);
        reasons.map_err(|reason| Refusal { reason, way_on })
    }
    fn verify(&self, studio: &Studio, plan: &Plan) -> Answer<Vec<bool>> {
        let held = plan.changes.iter().map(|change| self.holds(studio, change));
        Ok((held.collect(), NOTHING))
    }
}
