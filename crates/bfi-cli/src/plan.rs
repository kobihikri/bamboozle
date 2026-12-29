//! The dry run: an installer that installs nothing and a journal that says
//! what would have been.

use bfi_preset::ports::{Installer, Journal};
use bfi_preset::{Preset, Refusal};
use std::path::{Path, PathBuf};

/// The plan of an import into one folder, stated and never carried out.
pub struct Plan {
    dir: PathBuf,
}

impl Plan {
    pub fn into(dir: &Path) -> Self {
        let dir = dir.to_path_buf();
        Self { dir }
    }
}

impl Installer for Plan {
    fn install(&self, _identified: &Preset) -> Result<(), Refusal> {
        Ok(())
    }
}

impl Journal for Plan {
    fn record(&self, stage: &str, preset: &Preset) {
        let dir = self.dir.display();
        println!("would {stage}: {} into {dir}", preset.name());
    }
}
