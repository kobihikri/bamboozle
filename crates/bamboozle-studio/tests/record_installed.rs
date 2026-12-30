//! The tool keeps its own record of the filaments it installed, so it can
//! tell them from the user's own and remove only what it put there.

use bamboozle_studio::InstallRecord;
use std::fs;
use std::path::PathBuf;

mod scratch;
use scratch::scratch;

const RECORD_FILE: &str = "installed.txt";
const FIRST: &str = "Maker PLA @Bambu Lab H2C 0.4 nozzle";
const SECOND: &str = "Maker PETG @Bambu Lab P1P 0.4 nozzle";

/// Where one case keeps its record, in a folder not yet made.
fn record_file(case: &str) -> PathBuf {
    let dir = scratch(case);
    let cleared = fs::remove_dir_all(&dir);
    assert!(
        cleared.is_ok() || !dir.exists(),
        "the scratch folder is gone: {cleared:?}"
    );
    dir.join(RECORD_FILE)
}

#[test]
fn record_installed_names_are_kept_across_runs() {
    let file = record_file("record_installed_kept");
    let noted = [FIRST, SECOND, FIRST].map(|name| InstallRecord::at(&file).noting(name));

    assert!(
        noted.iter().all(Result::is_ok),
        "each install is noted: {noted:?}"
    );
    let later = InstallRecord::at(&file).names();
    assert_eq!(
        later,
        [FIRST, SECOND],
        "each filament once, in the order installed"
    );
}

#[test]
fn record_installed_forgets_what_was_removed() {
    let file = record_file("record_installed_forgets");
    let record = InstallRecord::at(&file);
    let changed = [
        record.noting(FIRST),
        record.noting(SECOND),
        record.forgetting(FIRST),
    ];

    assert!(
        changed.iter().all(Result::is_ok),
        "each change is kept: {changed:?}"
    );
    assert_eq!(
        record.names(),
        [SECOND],
        "the removed filament is no longer the tool's"
    );
}

#[test]
fn record_installed_is_empty_before_any_install() {
    let file = record_file("record_installed_empty");

    let names = InstallRecord::at(&file).names();
    assert!(
        names.is_empty(),
        "with no record nothing is the tool's: {names:?}"
    );
}
