//! The archive contract: `docs/contracts/archive.md`, held against a
//! package shaped like a vendor's, written here, and against plain text.
//! The files are read from where a test of this crate runs: its folder.

use bamboozle_preset::{packed, unpacked, NOT_A_BUNDLE};
use std::fs;

/// The sources of a zip of folders, filament files and process files, and
/// the zip made of them.
const SOURCES: &str = "../bamboozle-catalogue/tests/fixtures/esun/";
const PACKAGE: &str = "./Bambu_Lab.zip";
const PLAIN_TEXT: &str = "../../fixtures/refused/plain-text.bbsflmt";
/// What ends the name of an entry that is a folder.
const FOLDER_ENDS: char = '/';
/// The entries of the package, folders among them.
const ENTRIES: usize = 12;
/// How many bytes open an entry, written over to spoil the first.
const OPENING: usize = 4;

/// The bytes of a file.
fn read(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("no file at {path}: {error}"))
}

/// The bytes of one of the package's sources.
fn source(name: &str) -> Vec<u8> {
    read(&[SOURCES, name].concat())
}

// contract: ARC-1
#[test]
fn every_entry_is_answered_by_name_with_its_bytes_in_order() {
    let made = unpacked(&source(PACKAGE));
    let entries = made.unwrap_or_else(|refused| panic!("not unpacked: {refused}"));

    let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names.len(), ENTRIES, "folders and files alike: {names:?}");
    for (name, bytes) in &entries {
        let folder = name.ends_with(FOLDER_ENDS);
        let written = (!folder).then(|| source(name));
        let written = written.unwrap_or_default();
        assert_eq!(bytes, &written, "{name} as it was written");
    }
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_ne!(names, sorted, "the archive's order, not the alphabet's");
}

// contract: ARC-2
#[test]
fn bytes_that_are_no_archive_are_refused() {
    let refused = unpacked(&read(PLAIN_TEXT)).err();

    let why = refused.map(|refused| refused.reason().to_string());
    let why = why.unwrap_or_default();
    assert!(why.starts_with(NOT_A_BUNDLE), "plain text: {why:?}");
}

// contract: ARC-3
#[test]
fn an_archive_whose_entry_will_not_unpack_is_refused() {
    let mut spoiled = source(PACKAGE);
    spoiled
        .iter_mut()
        .take(OPENING)
        .for_each(|byte| *byte = u8::MIN);

    let refused = unpacked(&spoiled).err();

    let why = refused.map(|refused| refused.reason().to_string());
    let why = why.unwrap_or_default();
    assert!(
        !why.is_empty() && !why.starts_with(NOT_A_BUNDLE),
        "spoiled: {why:?}"
    );
}

// contract: ARC-4
#[test]
fn files_are_packed_as_they_were() {
    let entries = unpacked(&source(PACKAGE)).unwrap_or_default();
    let files = entries.into_iter();
    let files: Vec<_> = files.filter(|(_, bytes)| !bytes.is_empty()).collect();

    let made = packed(&files);

    let again = made.as_ref().map(|archive| unpacked(archive));
    assert!(!files.is_empty(), "there is something to pack");
    assert_eq!(again, Ok(Ok(files.clone())), "each file, in its order");
    assert_eq!(made, packed(&files), "and the same archive each time");
}
