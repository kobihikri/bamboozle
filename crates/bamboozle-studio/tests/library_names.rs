//! The names Studio's system profiles hold are listed, so that a custom
//! filament can be refused one of them: every profile file, and nothing else.

use bamboozle_preset::{Preset, INHERITS_KEY};
use bamboozle_studio::SystemProfileLibrary;
use std::fs;

mod support;

const CHILD: &str = "A child of each system profile in turn";
const NO_SUCH_FOLDER: &str = "no-system-profiles-here";

/// How many files the fixture's system profile set ships, counted on disk.
fn shipped() -> usize {
    let filaments = support::system_dir().join("BBL").join("filament");
    fs::read_dir(filaments).into_iter().flatten().count()
}

#[test]
fn library_names_lists_every_system_profile() {
    let library = SystemProfileLibrary::open(&support::system_dir());

    let names = library.names();

    let child_of = |name: &String| Preset::named(CHILD).with_text(INHERITS_KEY, name);
    let held = names
        .iter()
        .all(|name| library.resolve(&child_of(name)).is_ok());
    assert_eq!(names.len(), shipped(), "one name for each profile file");
    assert!(held, "and each is a profile the library holds");
}

#[test]
fn library_names_of_no_folder_are_none() {
    let nowhere = support::system_dir().join(NO_SUCH_FOLDER);

    let names = SystemProfileLibrary::open(&nowhere).names();

    assert!(
        names.is_empty(),
        "a folder that is not there names nothing: {names:?}"
    );
}
