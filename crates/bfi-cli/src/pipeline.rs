//! The skeleton pipeline: one stub standing in for every stage, wired at the
//! single composition site, so the command runs end to end before any stage
//! is real. Each later phase replaces one stub with the stage it proves.

use bfi_preset::ports::{
    import, BundleReader, Flattener, Identity, Installer, Journal, ProfileLibrary, Stages,
};
use bfi_preset::{Preset, Refusal, PRESET_EXTENSION};
use bfi_studio::user_filament_dir;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The name a bundle with no readable file name is imported under.
const UNNAMED: &str = "unnamed";

/// A stub of every stage: it yields one preset named for the bundle, hands
/// it through untouched, and writes it where Studio keeps custom filaments.
pub struct SkeletonStages {
    base_dir: PathBuf,
    preset_name: String,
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
        Self {
            base_dir: user_filament_dir(studio_dir),
            preset_name: stem.unwrap_or_else(|| UNNAMED.to_string()),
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
    fn read(&self, _bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        Ok(vec![Preset::named(&self.preset_name)])
    }
}

impl ProfileLibrary for SkeletonStages {
    fn chain(&self, _preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        Ok(Vec::new())
    }
}

impl Flattener for SkeletonStages {
    fn flatten(&self, preset: &Preset, _chain: &[Preset]) -> Preset {
        preset.clone()
    }
}

impl Identity for SkeletonStages {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        vec![flat.clone()]
    }
}

impl Installer for SkeletonStages {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        let written = self.write(identified);
        written.map_err(|error| Refusal::of(identified.name(), &failure(&self.base_dir, &error)))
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
    import(&stages, &bytes).map_err(String::from)
}
