//! The dry run: an installer that installs nothing and a journal that says
//! what would have been.

use crate::journal::{preset_path, JsonLines};
use bamboozle_preset::ports::{Installer, Journal};
use bamboozle_preset::{Preset, Refusal};
use std::path::{Path, PathBuf};

/// What a dry run's journal row says was decided about a preset's file.
const PLANNED: &str = "plan";

/// The plan of an import into one folder, stated and never carried out.
pub struct Plan<'a> {
    dir: PathBuf,
    journal: &'a JsonLines,
}

impl<'a> Plan<'a> {
    pub fn into(dir: &Path, journal: &'a JsonLines) -> Self {
        let dir = dir.to_path_buf();
        Self { dir, journal }
    }
}

impl Installer for Plan<'_> {
    fn install(&self, _identified: &Preset) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Journal for Plan<'_> {
    fn record(&self, stage: &str, preset: &Preset) {
        let dir = self.dir.display();
        println!("would {stage}: {} into {dir}", preset.name());
        self.journal
            .placed(PLANNED, &preset_path(&self.dir, preset));
    }
}
