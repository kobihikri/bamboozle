use std::path::PathBuf;

/// Where an installed Bambu Studio keeps its files.
/// Contract: docs/contracts/studio-locator.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Studio {
    /// Studio's data folder.
    pub data: PathBuf,
    /// The folder holding the user's own filament presets.
    pub filaments: PathBuf,
}
