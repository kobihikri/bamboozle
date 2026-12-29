//! The read stage made real: a vendor `.bbsflmt` bundle, which is a zip of
//! preset JSON, read from memory into the filament presets it holds.

use crate::{preset_from_json, Preset, PRESET_EXTENSION};
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// The entry that describes a bundle and is never a preset.
const BUNDLE_STRUCTURE: &str = "bundle_structure.json";
/// What parts a folder from a file in it, and a file's name from its extension.
const FOLDER_SEPARATOR: char = '/';
const EXTENSION_MARK: char = '.';
/// The most one entry may hold once unpacked; a preset is a few kilobytes.
const ENTRY_CEILING_BYTES: u64 = 4_194_304;
/// What each refusal reads as.
const NOT_A_BUNDLE: &str = "not a filament bundle";
const TOO_LARGE: &str = "unpacks past the size a preset may have";

/// Reads a vendor bundle the way Studio does: every preset JSON it holds,
/// whatever folder it sits in, and never `bundle_structure.json`.
pub struct ZipBundleReader;

impl ZipBundleReader {
    /// The filament presets a bundle holds, in the bundle's order.
    pub fn presets(&self, bundle: &[u8]) -> Result<Vec<Preset>, String> {
        let opened = ZipArchive::new(Cursor::new(bundle));
        let mut archive = opened.map_err(|error| format!("{NOT_A_BUNDLE}: {error}"))?;
        let entries = (usize::MIN..archive.len()).map(|at| entry(&mut archive, at));
        let named: Vec<(String, Vec<u8>)> = entries.collect::<Result<_, _>>()?;
        let presets = named.iter().filter(|(name, _)| is_preset(name));
        presets.map(|(name, bytes)| parsed(name, bytes)).collect()
    }
}

/// One entry's name and its unpacked bytes, refused when it unpacks past the ceiling.
fn entry(archive: &mut ZipArchive<Cursor<&[u8]>>, at: usize) -> Result<(String, Vec<u8>), String> {
    let file = archive.by_index(at).map_err(|error| error.to_string())?;
    let name = file.name().map_err(|error| error.to_string())?.into_owned();
    let mut bytes = Vec::new();
    let read = file.take(ENTRY_CEILING_BYTES.saturating_add(u64::from(true)));
    read_whole(read, &mut bytes).map_err(|error| format!("{name}: {error}"))?;
    let within = bytes.len() as u64 <= ENTRY_CEILING_BYTES;
    within
        .then_some((name.clone(), bytes))
        .ok_or(format!("{name} {TOO_LARGE}"))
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

fn parsed(name: &str, bytes: &[u8]) -> Result<Preset, String> {
    preset_from_json(bytes).map_err(|cause| format!("{name}: {cause}"))
}
