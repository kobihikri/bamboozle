//! The skeleton pipeline: one stub standing in for every stage, wired at the
//! single composition site, so the command runs end to end before any stage
//! is real. Each later phase replaces one stub with the stage it proves.

use crate::FILAMENT;
use bfi_preset::ports::{
    import, BundleReader, Flattener, Identity, Installer, Journal, ProfileLibrary, Stages,
};
use bfi_preset::Preset;
use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Where Studio keeps custom filaments, under its data directory: the user
/// folder, the preset folder of nobody logged in, the kind, the standalone ones.
const BASE_UNDER_STUDIO: [&str; 4] = ["user", "default", FILAMENT, "base"];
const PRESET_EXTENSION: &str = "json";
/// The name a bundle with no readable file name is imported under.
const UNNAMED: &str = "unnamed";

/// A stub of every stage: it yields one preset named for the bundle, hands
/// it through untouched, and writes it where Studio keeps custom filaments.
pub struct SkeletonStages {
    base_dir: PathBuf,
    preset_name: String,
    failures: RefCell<Vec<String>>,
}

/// What could not be read or written, and why.
fn failure(place: &Path, error: &io::Error) -> String {
    format!("{}: {error}", place.display())
}

impl SkeletonStages {
    fn new(studio_dir: &Path, bundle: &Path) -> Self {
        let stem = bundle
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned());
        let base = BASE_UNDER_STUDIO.iter();
        Self {
            base_dir: base.fold(studio_dir.to_path_buf(), |dir, part| dir.join(part)),
            preset_name: stem.unwrap_or_else(|| UNNAMED.to_string()),
            failures: RefCell::new(Vec::new()),
        }
    }

    fn write(&self, preset: &Preset) -> io::Result<()> {
        fs::create_dir_all(&self.base_dir)?;
        let file = format!("{}.{PRESET_EXTENSION}", preset.name());
        let body = format!("{{\"name\": {:?}}}\n", preset.name());
        fs::write(self.base_dir.join(file), body)
    }
}

impl BundleReader for SkeletonStages {
    fn read(&self, _bundle: &[u8]) -> Vec<Preset> {
        vec![Preset::named(&self.preset_name)]
    }
}

impl ProfileLibrary for SkeletonStages {
    fn chain(&self, _preset: &Preset) -> Vec<Preset> {
        Vec::new()
    }
}

impl Flattener for SkeletonStages {
    fn flatten(&self, preset: &Preset, _chain: &[Preset]) -> Preset {
        preset.clone()
    }
}

impl Identity for SkeletonStages {
    fn identify(&self, flat: &Preset) -> Preset {
        flat.clone()
    }
}

impl Installer for SkeletonStages {
    fn install(&self, identified: &Preset) {
        if let Err(error) = self.write(identified) {
            let failed = failure(&self.base_dir, &error);
            self.failures.borrow_mut().push(failed);
        }
    }
}

impl Journal for SkeletonStages {
    fn record(&self, stage: &str, preset: &Preset) {
        println!("{stage}: {}", preset.name());
    }
}

/// Imports one bundle into a Studio directory through the stub stages,
/// answering the presets installed or the reason nothing could be.
pub fn run(studio_dir: &Path, bundle: &Path) -> Result<Vec<Preset>, String> {
    let bytes = fs::read(bundle).map_err(|error| failure(bundle, &error))?;
    let stub = SkeletonStages::new(studio_dir, bundle);
    let stages: Stages<'_> = (&stub, &stub, &stub, &stub, &stub, &stub);
    let installed = import(&stages, &bytes);
    match stub.failures.take().into_iter().next() {
        Some(failed) => Err(failed),
        None => Ok(installed),
    }
}
