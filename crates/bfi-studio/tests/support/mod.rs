//! What this crate's fixtures share: where the fixture system profiles stand.

use std::path::{Path, PathBuf};

const SYSTEM_PROFILES: &str = "../../fixtures/studio-system";

/// The fixture copy of Studio's system profile directory.
pub fn system_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SYSTEM_PROFILES)
}
