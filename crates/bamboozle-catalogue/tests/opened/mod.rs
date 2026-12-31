//! The bring of a package the browser unpacked as it saved it: the folder it
//! left is taken as the package it was.

use std::fs;
use std::path::Path;

use bamboozle_catalogue::{Bring, Esun};
use bamboozle_preset::unpacked;
use bamboozle_run::Acquisition;

use crate::brought::folder;

/// The folder everything in the package is under.
const ABOVE: &str = "Bambu Lab";

/// The package as it is published.
fn published() -> &'static [u8] {
    include_bytes!("../fixtures/esun/Bambu_Lab.zip")
}

/// Every file of an archive by its name, in the order of the names.
fn files(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    let entries = unpacked(archive).unwrap_or_default().into_iter();
    let mut files: Vec<_> = entries.filter(|(_, bytes)| !bytes.is_empty()).collect();
    files.sort_unstable();
    files
}

/// Lays the published package in this folder, unpacked under this name.
fn laid(downloads: &Path, named: &str) {
    for (name, bytes) in files(published()) {
        let path = downloads.join(name.replacen(ABOVE, named, usize::from(true)));
        let above = path.parent().unwrap_or(downloads);
        let written = fs::create_dir_all(above).and_then(|()| fs::write(&path, bytes));
        assert!(written.is_ok(), "{name} is laid: {written:?}");
    }
}

// contract: ACQ-15
#[test]
fn an_unpacked_download_is_taken_as_the_package_it_was() {
    let names = [ABOVE, "Bambu Lab 2"];
    for (at, named) in names.into_iter().enumerate() {
        let downloads = folder(&format!("bring-unpacked-{at}"));
        laid(&downloads, named);
        let bring = Bring::looking_in(downloads.clone());

        let made = bring.package(&Esun);

        let (package, moved) = made.unwrap_or_else(|refused| panic!("{named}: {refused:?}"));
        assert_eq!(
            files(&package.bytes),
            files(published()),
            "every file of {named}"
        );
        assert_eq!(usize::try_from(moved).ok(), Some(package.bytes.len()));
        let source = downloads.join(named).display().to_string();
        assert_eq!(package.source, source, "said where it was found");
        assert!(bring.retrieved(&Esun).is_some(), "and it has a date");
    }
}

// contract: ACQ-15
#[test]
fn an_unpacked_download_is_no_folder_of_another_name_or_with_nothing_in_it() {
    let downloads = folder("bring-not-unpacked");
    laid(&downloads, "Bambu Lab models");
    let empty = fs::create_dir_all(downloads.join(ABOVE));

    let bring = Bring::looking_in(downloads);

    assert!(empty.is_ok() && bring.package(&Esun).is_err());
    assert_eq!(bring.retrieved(&Esun), None);
}
