//! A catalogue is read through one port; a folder laid out as the vendor
//! lays out its site is one source behind it, and it never reads outside
//! itself whatever path an index names.

use bamboozle_preset::{CatalogueSource, FolderCatalogue};
use std::fs;
use std::path::{Path, PathBuf};

const INDEX: &str = r#"{"presets":[]}"#;
const PRESET_PATH: &str = "preset/Maker PLA/BBL/H2C/Maker PLA @BBL H2C.json";
const PRESET: &str = r#"{"name":"Maker PLA @BBL H2C"}"#;
const OUTSIDE: &str = "outside.json";

/// A catalogue folder for one case, with a file beside it that is not part of it.
fn catalogue(case: &str) -> PathBuf {
    let around = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    let dir = around.join("site");
    let preset = dir.join(PRESET_PATH);
    let made = preset.parent().map(fs::create_dir_all);
    let files = [
        (dir.join("index.json"), INDEX),
        (preset, PRESET),
        (around.join(OUTSIDE), PRESET),
    ];
    let written: Vec<_> = files
        .iter()
        .map(|(file, text)| fs::write(file, text))
        .collect();
    assert!(
        made.is_some() && written.iter().all(Result::is_ok),
        "the catalogue is laid out: {written:?}"
    );
    dir
}

// contract: SRC-1
#[test]
fn catalogue_source_folder_gives_its_index_and_presets() {
    let source = FolderCatalogue::in_folder(&catalogue("catalogue_source_folder_gives"));

    let read = [source.index(), source.preset(PRESET_PATH)];

    let expected = [INDEX, PRESET].map(|text| Ok(text.as_bytes().to_vec()));
    assert_eq!(
        read, expected,
        "the index, and a preset at the path the index names"
    );
}

// contract: SRC-2
#[test]
fn catalogue_source_folder_refuses_a_path_outside_it() {
    let source = FolderCatalogue::in_folder(&catalogue("catalogue_source_folder_refuses"));

    let read = source.preset(&format!("../{OUTSIDE}"));

    assert!(
        read.is_err(),
        "a path that leaves the catalogue is not read: {read:?}"
    );
}

// contract: SRC-3
#[test]
fn catalogue_source_folder_names_a_missing_preset() {
    let source = FolderCatalogue::in_folder(&catalogue("catalogue_source_folder_missing"));

    let read = source
        .preset(OUTSIDE)
        .map_err(|refusal| refusal.to_string());

    let named = read.as_ref().is_err_and(|said| said.contains(OUTSIDE));
    assert!(
        named,
        "a preset the catalogue lacks is refused by its path: {read:?}"
    );
}
