//! The dry run of Studio's folder, as the run's preset writer: each change
//! is answered as the writer over the same folder would answer it now, with
//! the files it would touch and the bytes it would write, or its refusal,
//! and nothing is written.

use std::fs;
use std::path::{Path, PathBuf};

use bamboozle_preset::Refusal as Cause;
use bamboozle_run::{Answer, Change, Files, Plan, Preset, PresetWriter, Refusal, Studio};

use crate::collision::{system_refusal, twin_refusal};
use crate::library::SystemProfileLibrary;
use crate::removal::allowed;
use crate::standalone::standalone;
use crate::writer::{info, pair, touched, FolderWriter};

const NOTHING: u64 = 0;

/// The writer of a dry run over one Studio's folder.
/// Contract: docs/contracts/preset-writer.md
pub struct DryRun {
    writer: FolderWriter,
}

/// Why a name is held by a system preset or by a preset of the user's that
/// inherits one, when it is.
fn held(library: &SystemProfileLibrary, dir: &Path, name: &str) -> Result<(), Cause> {
    let system = system_refusal(&library.names(), name);
    let taken = system.or_else(|| twin_refusal(dir, name));
    taken.map_or(Ok(()), Err)
}

impl DryRun {
    /// The name this strategy's calls are recorded under.
    pub const NAME: &str = "dry-run";

    /// The dry run of what this writer would do.
    pub fn of(writer: FolderWriter) -> Self {
        Self { writer }
    }

    /// What writing one preset would touch, or why it would be refused.
    fn would_add(&self, studio: &Studio, preset: &Preset) -> Result<(Files, u64), Cause> {
        let (dir, name) = (studio.filaments.as_path(), preset.name.as_str());
        let library = SystemProfileLibrary::open(&self.writer.system);
        let (_, json) = standalone(&library, studio, preset)?;
        let pair = pair(dir, name);
        let [standing, beside] = pair.each_ref().map(|file| fs::read_to_string(file).ok());
        self.writer.free(name, standing.is_some())?;
        if standing.as_ref() == Some(&json) {
            return Ok((Files::default(), NOTHING));
        }
        let stood = [standing.is_some(), beside.is_some()];
        let written = json.len() + info(studio, beside).len();
        let bytes = u64::try_from(written).unwrap_or(u64::MAX);
        held(&library, dir, name).map(|()| (touched(pair, stood), bytes))
    }

    /// What removing one preset would take, or why it would be refused.
    fn would_remove(&self, studio: &Studio, name: &str) -> Result<(Files, u64), Cause> {
        allowed(&self.writer.record, name)?;
        let stood = pair(&studio.filaments, name).into_iter();
        let removed: Vec<PathBuf> = stood.filter(|file| file.exists()).collect();
        let files = Files {
            removed,
            ..Files::default()
        };
        Ok((files, NOTHING))
    }

    fn would(&self, studio: &Studio, change: &Change) -> Result<(Files, u64), Cause> {
        match change {
            Change::Add(preset) => self.would_add(studio, preset),
            Change::Remove(name) => self.would_remove(studio, name),
        }
    }
}

impl PresetWriter for DryRun {
    fn apply(&self, studio: &Studio, change: &Change) -> Answer<Files> {
        let would = self.would(studio, change);
        let (reasons, way_on) = (would.map_err(|cause| cause.to_string()), None);
        reasons.map_err(|reason| Refusal { reason, way_on })
    }
    fn verify(&self, studio: &Studio, plan: &Plan) -> Answer<Vec<bool>> {
        let changes = plan.changes.iter();
        let accepted = changes.map(|change| self.would(studio, change).is_ok());
        Ok((accepted.collect(), NOTHING))
    }
}
