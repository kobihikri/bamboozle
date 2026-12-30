//! The read stage made real: a vendor `.bbsflmt` bundle, which is a zip of
//! preset JSON, read from memory into the filament presets it holds, or
//! refused whole naming the entry at fault.

use crate::{preset_from_json, Preset, Refusal, PRESET_EXTENSION};
use std::fmt::Display;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// The entry that describes a bundle and is never a preset.
const BUNDLE_STRUCTURE: &str = "bundle_structure.json";
/// What parts a folder from a file in it, and a file's name from its extension.
const FOLDER_SEPARATOR: char = '/';
const EXTENSION_MARK: char = '.';
/// The most one entry may hold once unpacked; a preset is a few kilobytes.
const ENTRY_CEILING_BYTES: u64 = 4_194_304;
/// The keys every filament preset carries: its own id, and the version it was written for.
pub const FILAMENT_ID_KEY: &str = "filament_settings_id";
pub const VERSION_KEY: &str = "version";
/// What a refusal names when no single entry is at fault.
const WHOLE_BUNDLE: &str = "the bundle";
/// Why a bundle is refused.
pub const NOT_A_BUNDLE: &str = "not a filament bundle";
pub const NOT_A_FILAMENT: &str = "not a filament preset";
pub const NO_VERSION: &str = "states no version";
const NOT_UNPACKED: &str = "cannot be unpacked";
const NOT_A_PRESET: &str = "holds no preset";
const TOO_LARGE: &str = "unpacks past the size a preset may have";

/// Reads a vendor bundle the way Studio does: every preset JSON it holds,
/// whatever folder it sits in, and never `bundle_structure.json`.
pub struct ZipBundleReader;

impl ZipBundleReader {
    /// The filament presets a bundle holds, in the bundle's order.
    pub fn presets(&self, bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        let named = unpacked(bundle)?;
        let presets = named.iter().filter(|(name, _)| is_preset(name));
        presets.map(|(name, bytes)| parsed(name, bytes)).collect()
    }
}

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

/// One entry's name and its unpacked bytes, refused when it unpacks past the ceiling.
fn entry(archive: &mut ZipArchive<Cursor<&[u8]>>, at: usize) -> Result<(String, Vec<u8>), Refusal> {
    let unpacked = |error: &dyn Display| caused(WHOLE_BUNDLE, NOT_UNPACKED, error);
    let file = archive.by_index(at).map_err(|error| unpacked(&error))?;
    let name = file.name().map_err(|error| unpacked(&error))?.into_owned();
    let mut bytes = Vec::new();
    let read = file.take(ENTRY_CEILING_BYTES.saturating_add(u64::from(true)));
    read_whole(read, &mut bytes).map_err(|error| caused(&name, NOT_UNPACKED, &error))?;
    let within = bytes.len() as u64 <= ENTRY_CEILING_BYTES;
    let too_large = Refusal::of(&name, TOO_LARGE);
    within.then_some((name, bytes)).ok_or(too_large)
}

fn read_whole(mut from: impl Read, into: &mut Vec<u8>) -> std::io::Result<usize> {
    from.read_to_end(into)
}

/// Whether an entry is a preset: a JSON file, in any folder, that is not the
/// bundle's own description.
fn is_preset(name: &str) -> bool {
    let file_name = name.rsplit(FOLDER_SEPARATOR).next().unwrap_or(name);
    let extension = file_name
        .rsplit_once(EXTENSION_MARK)
        .map(|(_, extension)| extension);
    extension == Some(PRESET_EXTENSION) && file_name != BUNDLE_STRUCTURE
}

fn parsed(name: &str, bytes: &[u8]) -> Result<Preset, Refusal> {
    let read = preset_from_json(bytes).map_err(|cause| caused(name, NOT_A_PRESET, &cause));
    read.and_then(|preset| versioned_filament(name, preset))
}

/// The preset when it is a filament preset that states its version, refused
/// by the first of the two it fails.
fn versioned_filament(name: &str, preset: Preset) -> Result<Preset, Refusal> {
    let lacks = |key: &str| preset.value(key).is_none();
    let demands = [(FILAMENT_ID_KEY, NOT_A_FILAMENT), (VERSION_KEY, NO_VERSION)];
    let failed = demands.into_iter().find(|(key, _)| lacks(key));
    match failed {
        Some((_, reason)) => Err(Refusal::of(name, reason)),
        None => Ok(preset),
    }
}
