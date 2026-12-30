//! A filament the tool installed taken out of Studio's folder again: its
//! preset, its `.info`, and its line in the tool's record.
//!
//! The record decides. A filament it does not name is refused whatever it is
//! called, so nothing the user made is ever removed. The preset goes first:
//! an `.info` left alone names no preset, while a preset left alone would be
//! taken for one the cloud has never seen. The record is changed last, so a
//! removal cut short can be asked for again.

use crate::info::INFO_EXTENSION;
use crate::record::InstallRecord;
use bamboozle_preset::{Refusal, PRESET_EXTENSION};
use std::fs;
use std::io;
use std::path::Path;

/// What a filament the record does not name is refused as.
const NOT_THE_TOOLS: &str = "was not installed by this tool, so it is left alone";
/// What a removal the disk refused reads as.
const NOT_REMOVED: &str = "was not removed";

/// Whether a filament may be removed: only one the record names.
pub fn allowed(record: &InstallRecord, name: &str) -> Result<(), Refusal> {
    let recorded = record.names().iter().any(|noted| noted == name);
    let allowed = recorded.then_some(());
    allowed.ok_or_else(|| Refusal::of(name, NOT_THE_TOOLS))
}

/// Removes a filament from a folder, or says why it stands. Only a filament
/// the record names is removed; a file of it already gone is no failure.
pub fn removed(dir: &Path, record: &InstallRecord, name: &str) -> Result<(), Refusal> {
    allowed(record, name)?;
    let mut files = [PRESET_EXTENSION, INFO_EXTENSION].into_iter();
    let gone = files.try_for_each(|extension| absent(&dir.join(format!("{name}.{extension}"))));
    let settled = gone.and_then(|()| record.forgetting(name));
    settled.map_err(|error| Refusal::of(name, &format!("{NOT_REMOVED}: {error}")))
}

/// Deletes a file; one that is not there is already as asked.
fn absent(file: &Path) -> io::Result<()> {
    let deleted = fs::remove_file(file);
    deleted.or_else(|error| missing(error).then_some(()).ok_or(error_again(file)))
}

/// Whether a failure says only that the file was not there.
fn missing(error: io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

/// The failure of a file that stands and could not be deleted.
fn error_again(file: &Path) -> io::Error {
    io::Error::other(file.display().to_string())
}
