use std::path::PathBuf;

/// The files one call touched.
/// Contract: docs/contracts/preset-writer.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files {
    /// Files that did not exist before the call.
    pub created: Vec<PathBuf>,
    /// Files whose content the call replaced.
    pub changed: Vec<PathBuf>,
    /// Files the call deleted.
    pub removed: Vec<PathBuf>,
}
