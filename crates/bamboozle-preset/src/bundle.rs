//! A vendor's package, which is a zip archive, unpacked from memory into
//! the entries it holds, or refused whole naming the entry at fault.

use crate::Refusal;
use std::fmt::Display;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// The most one entry may hold once unpacked; a preset is a few kilobytes.
const ENTRY_CEILING_BYTES: u64 = 4_194_304;
/// The keys every filament preset carries: its own id, and the version it was written for.
/// Contract: docs/contracts/preset-files.md
pub const SETTINGS_ID_KEY: &str = "filament_settings_id";
/// Contract: docs/contracts/preset-files.md
pub const VERSION_KEY: &str = "version";
/// What a refusal names when no single entry is at fault.
const WHOLE_BUNDLE: &str = "the bundle";
/// Why an archive is refused.
/// Contract: docs/contracts/archive.md
pub const NOT_A_BUNDLE: &str = "not a filament bundle";
const NOT_UNPACKED: &str = "cannot be unpacked";
const TOO_LARGE: &str = "unpacks past the size a preset may have";

/// Every entry of a zip archive held in memory: its name as the archive
/// spells it and its bytes unpacked, in the archive's order.
/// Contract: docs/contracts/archive.md
pub fn unpacked(archive: &[u8]) -> Result<Vec<(String, Vec<u8>)>, Refusal> {
    let opened = ZipArchive::new(Cursor::new(archive));
    let mut archive = opened.map_err(|error| caused(WHOLE_BUNDLE, NOT_A_BUNDLE, &error))?;
    let entries = (usize::MIN..archive.len()).map(|at| entry(&mut archive, at));
    entries.collect()
}

/// A refusal whose reason carries the cause beneath it.
fn caused(entry: &str, reason: &str, cause: &dyn Display) -> Refusal {
    Refusal::of(entry, &format!("{reason}: {cause}"))
}

/// The refusal of an archive one of whose entries would not unpack.
pub(crate) fn stopped<E: Display>(cause: E) -> Refusal {
    caused(WHOLE_BUNDLE, NOT_UNPACKED, &cause)
}

/// One entry's name and its unpacked bytes, refused when it unpacks past the ceiling.
fn entry(archive: &mut ZipArchive<Cursor<&[u8]>>, at: usize) -> Result<(String, Vec<u8>), Refusal> {
    let file = archive.by_index(at).map_err(stopped)?;
    let name = file.name().map_err(stopped)?.into_owned();
    let mut bytes = Vec::new();
    let read = file.take(ENTRY_CEILING_BYTES.saturating_add(u64::from(true)));
    read_whole(read, &mut bytes).map_err(stopped)?;
    let within = bytes.len() as u64 <= ENTRY_CEILING_BYTES;
    let too_large = Refusal::of(&name, TOO_LARGE);
    within.then_some((name, bytes)).ok_or(too_large)
}

fn read_whole(mut from: impl Read, into: &mut Vec<u8>) -> std::io::Result<usize> {
    from.read_to_end(into)
}
