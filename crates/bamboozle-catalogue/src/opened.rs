//! A package a browser unpacked as it saved it, which some do unasked: the
//! folder it left, made a package again. A package is folders of preset files
//! under one folder of its own name. Linear in the files of that folder.

use std::fs;
use std::path::{Path, PathBuf};

use bamboozle_preset::{packed, PRESET_EXTENSION};

/// What parts the names of a package's folders.
const UNDER: &str = "/";

/// A name's words in lower case, whatever stands between them.
fn words(name: &str) -> Vec<String> {
    let parts = name.split(|letter: char| !letter.is_alphanumeric());
    let parts = parts.filter(|part| !part.is_empty());
    parts.map(str::to_lowercase).collect()
}

/// Whether a folder is named as the package is, or is a further copy of it,
/// which a browser numbers.
fn named(folder: &str, package: &Path) -> bool {
    let package = package.file_stem().unwrap_or_default().to_string_lossy();
    let (folder, package) = (words(folder), words(&package));
    let after = folder.strip_prefix(package.as_slice());
    let number = |word: &String| word.parse::<u8>().is_ok();
    after.is_some_and(|after| after.iter().all(number))
}

/// What a folder holds, by path, in the order of the names.
fn held(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    paths.sort_unstable();
    paths
}

fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// Every preset file a folder down, by its name in the package, whose own
/// folder has no number.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let whole = name(folder);
    let numbered = |letter: char| !letter.is_alphabetic();
    let above = whole.trim_end_matches(numbered);
    let inside = held(folder).into_iter().flat_map(|folder| held(&folder));
    let presets = inside.filter(|path| {
        path.extension()
            .is_some_and(|kind| kind == PRESET_EXTENSION)
    });
    let read = presets.filter_map(|path| {
        let between = name(path.parent()?);
        let within = [above, &between, &name(&path)].join(UNDER);
        Some((within, fs::read(&path).ok()?))
    });
    read.collect()
}

/// The package of this name that lies unpacked in a folder, as an archive
/// again, with the folder it lies in; the last by name when there are several.
pub(crate) fn repacked(downloads: &Path, package: &str) -> Option<(Vec<u8>, PathBuf)> {
    let mut there = held(downloads);
    there.retain(|path| named(&name(path), Path::new(package)));
    let full = |path: PathBuf| Some((files(&path), path)).filter(|(files, _)| !files.is_empty());
    let (files, path) = there.into_iter().rev().find_map(full)?;
    packed(&files).ok().map(|archive| (archive, path))
}
