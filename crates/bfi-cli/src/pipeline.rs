//! The import pipeline, composed at this one site: the bundle reader, Studio's
//! system profiles, the flattener, the identity rule and the folder installer,
//! each behind its port.

use bfi_preset::ports::{import, BundleReader, Identity, Installer, Journal, Stages};
use bfi_preset::{standalone_presets, Preset, Refusal, StudioFlattener, ZipBundleReader};
use bfi_studio::{
    logged_in_folder, new_info, user_filament_dir, FolderInstaller, SystemProfileLibrary,
};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// The stages that depend on one Studio directory: who is logged in there,
/// where their custom filaments stand, and the `.info` a new preset gets.
pub struct StudioStages {
    user: Option<String>,
    folder: FolderInstaller,
    info: String,
}

/// Seconds since the epoch, as a `.info` file states its time.
fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map(|elapsed| elapsed.as_secs()).unwrap_or_default()
}

impl StudioStages {
    fn of(studio_dir: &Path) -> Self {
        let user = logged_in_folder(studio_dir);
        let info = new_info(user.as_deref(), now());
        let folder = FolderInstaller::into(&user_filament_dir(studio_dir));
        Self { user, folder, info }
    }
}

impl BundleReader for StudioStages {
    fn read(&self, bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        ZipBundleReader.presets(bundle)
    }
}

impl Identity for StudioStages {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        standalone_presets(flat, self.user.as_deref(), &[])
    }
}

impl Installer for StudioStages {
    fn install(&self, identified: &Preset) -> Result<(), Refusal> {
        self.folder.install(identified, &self.info)
    }
}

impl Journal for StudioStages {
    fn record(&self, stage: &str, preset: &Preset) {
        println!("{stage}: {}", preset.name());
    }
}

/// Imports one bundle into a Studio directory against a set of system
/// profiles, answering the presets installed or why nothing was.
pub fn run(studio_dir: &Path, system_dir: &Path, bundle: &Path) -> Result<Vec<Preset>, String> {
    let read = fs::read(bundle);
    let bytes = read.map_err(|error| format!("{}: {error}", bundle.display()))?;
    let studio = StudioStages::of(studio_dir);
    let library = SystemProfileLibrary::open(system_dir);
    let stages: Stages<'_> = (
        &studio,
        &library,
        &StudioFlattener,
        &studio,
        &studio,
        &studio,
    );
    import(&stages, &bytes).map_err(String::from)
}
