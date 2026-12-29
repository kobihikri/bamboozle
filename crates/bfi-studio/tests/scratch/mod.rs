//! Where a test keeps the files it writes: a folder of its own under the
//! build's temporary directory.

use std::path::{Path, PathBuf};

/// The scratch folder of one case; nothing here creates it.
pub fn scratch(case: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(case)
}
