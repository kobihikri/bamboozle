//! The generic filament presets of the Bambu Studio on this machine, read
//! from the system profiles it keeps on disk. They are read once, when first
//! asked for: linear in the profiles Studio keeps.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use bamboozle_run::Generics;

use crate::library::SystemProfileLibrary;

/// What the name of every generic preset begins with.
const GENERIC: &str = "Generic ";

/// Studio's own generic presets.
/// Contract: docs/contracts/generics.md
pub struct StudioGenerics {
    system: PathBuf,
    read: OnceCell<Vec<(String, Vec<String>)>>,
}

impl StudioGenerics {
    /// The generic presets among the system profiles in this folder; nothing
    /// is read yet.
    pub fn under(system: &Path) -> Self {
        let (system, read) = (system.to_path_buf(), OnceCell::new());
        Self { system, read }
    }
}

impl Generics for StudioGenerics {
    fn held(&self) -> &[(String, Vec<String>)] {
        let read = || SystemProfileLibrary::open(&self.system).listing(GENERIC);
        self.read.get_or_init(read)
    }
}
