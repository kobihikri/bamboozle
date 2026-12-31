//! A catalogue kept in a folder laid out as a vendor lays out its site: the
//! index at the top, each preset at the path the index names. It serves a
//! copy the user downloaded, and every test of the catalogue.
//!
//! A path comes from an index nobody here wrote, so one that would leave the
//! folder is refused before anything is read.

use crate::catalogue_source::CatalogueSource;
use crate::Refusal;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The file a catalogue's index is kept in.
/// Contract: docs/contracts/vendor-source.md
pub const INDEX_FILE: &str = "index.json";
/// What a path that would leave the folder is refused as.
const OUTSIDE: &str = "names a place outside the catalogue";
/// What a file the folder does not give is refused as.
const NOT_READ: &str = "was not read from the catalogue";

/// The catalogue one folder holds.
/// Contract: docs/contracts/vendor-source.md
pub struct FolderCatalogue {
    dir: PathBuf,
}

impl FolderCatalogue {
    /// The catalogue kept in this folder; nothing is read yet.
    pub fn in_folder(dir: &Path) -> Self {
        let dir = dir.to_path_buf();
        Self { dir }
    }

    /// A file of the folder, by a path that stays inside it.
    fn file(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let mut parts = Path::new(path).components();
        let within = parts.all(|part| matches!(part, Component::Normal(_)));
        let allowed = within.then_some(());
        allowed.ok_or_else(|| Refusal::of(path, OUTSIDE))?;
        let read = fs::read(self.dir.join(path));
        read.map_err(|error| Refusal::of(path, &format!("{NOT_READ}: {error}")))
    }
}

impl CatalogueSource for FolderCatalogue {
    fn index(&self) -> Result<Vec<u8>, Refusal> {
        self.file(INDEX_FILE)
    }

    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        self.file(path)
    }
}
