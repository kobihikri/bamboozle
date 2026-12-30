//! The tool's own record of the filaments it installed: one name on each
//! line of one file. A filament is the tool's because this record names it,
//! never because of how it is named, so a filament the user made under the
//! same pattern is never taken for the tool's.
//!
//! Each change reads the record and writes it whole through a second file
//! and a rename, so a run cut short leaves the record as it was. Linear in
//! the filaments recorded.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What the record's file ends with while it is being written.
const WRITING_EXTENSION: &str = "writing";

/// The record kept in one file.
pub struct InstallRecord {
    file: PathBuf,
}

impl InstallRecord {
    /// The record kept in this file; nothing is read or made yet.
    pub fn at(file: &Path) -> Self {
        let file = file.to_path_buf();
        Self { file }
    }

    /// The filaments the tool installed, in the order installed; none when
    /// no record stands.
    pub fn names(&self) -> Vec<String> {
        let kept = fs::read_to_string(&self.file).unwrap_or_default();
        let lines = kept.lines().filter(|line| !line.is_empty());
        lines.map(str::to_string).collect()
    }

    /// Notes a filament as installed by the tool; one already noted stays
    /// where it stands.
    pub fn noting(&self, name: &str) -> io::Result<()> {
        let mut names = self.names();
        let known = names.iter().any(|noted| noted == name);
        names.extend((!known).then(|| name.to_string()));
        self.kept(&names)
    }

    /// Forgets a filament the tool no longer has installed.
    pub fn forgetting(&self, name: &str) -> io::Result<()> {
        let mut names = self.names();
        names.retain(|noted| noted != name);
        self.kept(&names)
    }

    /// Writes the whole record beside its file, then moves it into place.
    fn kept(&self, names: &[String]) -> io::Result<()> {
        let folder = self.file.parent().unwrap_or(Path::new(""));
        fs::create_dir_all(folder)?;
        let lines: String = names.iter().map(|name| format!("{name}\n")).collect();
        let writing = self.file.with_extension(WRITING_EXTENSION);
        fs::write(&writing, lines)?;
        fs::rename(&writing, &self.file)
    }
}
