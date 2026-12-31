//! The keeping row of the acquisition suite: what was had once is had again
//! when its strategy refuses, with the time it was retrieved.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use bamboozle_catalogue::{Bring, Fetch, Keep};
use bamboozle_run::{Acquisition, Answer, Package};

use crate::brought::{folder, kept, vendor, PAGE};
use crate::{PACKAGE, PACKAGE_NAME};

/// A strategy that keeps what is brought to one folder in another.
fn keeping(downloads: &str, store: PathBuf) -> (PathBuf, Keep) {
    let downloads = folder(downloads);
    let bring = Bring::looking_in(downloads.clone());
    (downloads, Keep::of(Box::new(bring), store))
}

fn bytes(made: Answer<Package>) -> Option<Vec<u8>> {
    made.ok().map(|(package, _)| package.bytes)
}

// contract: ACQ-12
#[test]
fn a_package_is_kept_and_answers_when_it_cannot_be_had_again() {
    let (downloads, keep) = keeping("keep-brought", folder("keep-store"));
    let vendor = vendor(PAGE);
    let (never, unknown) = (keep.package(&vendor), keep.retrieved(&vendor));
    kept(&downloads, PACKAGE_NAME, false);

    let first = keep.package(&vendor);
    let had = keep.retrieved(&vendor);
    let gone = fs::remove_dir_all(&downloads);
    let again = keep.package(&vendor);

    assert!(gone.is_ok() && never.is_err(), "nothing kept: {never:?}");
    assert_eq!(unknown, None, "and no time for it");
    assert_eq!(bytes(first).as_deref(), Some(PACKAGE.as_bytes()));
    assert_eq!(bytes(again).as_deref(), Some(PACKAGE.as_bytes()), "again");
    assert!(had.is_some() && had == keep.retrieved(&vendor), "{had:?}");
}

// contract: ACQ-12
#[test]
fn a_package_is_kept_with_the_time_it_was_retrieved() {
    let (downloads, keep) = keeping("keep-dated", folder("keep-dated-store"));
    let vendor = vendor(PAGE);
    kept(&downloads, PACKAGE_NAME, true);

    let made = keep.package(&vendor);
    let gone = fs::remove_dir_all(&downloads);

    assert!(made.is_ok() && gone.is_ok(), "had, then gone: {made:?}");
    assert_eq!(keep.retrieved(&vendor), Some(SystemTime::UNIX_EPOCH));
    let fetch = Fetch::within(Duration::ZERO, u64::MIN);
    assert_eq!(fetch.retrieved(&vendor), None, "a fetch is of this moment");
}

// contract: ACQ-12
#[test]
fn a_package_is_kept_only_where_it_can_be_and_answered_all_the_same() {
    let taken = folder("keep-taken").join(PACKAGE_NAME);
    let written = fs::write(&taken, PACKAGE);
    let (downloads, keep) = keeping("keep-nowhere", taken);
    kept(&downloads, PACKAGE_NAME, false);

    let made = keep.package(&vendor(PAGE));

    assert!(written.is_ok() && made.is_ok(), "answered: {made:?}");
}

// contract: ACQ-12
#[test]
fn a_package_is_kept_under_the_ways_of_the_strategy_that_had_it() {
    let (downloads, keep) = keeping("keep-ways", folder("keep-ways-store"));
    let (vendor, bring) = (vendor(PAGE), Bring::looking_in(downloads.clone()));

    assert_eq!(keep.folder(&vendor), Some(downloads));
    assert_eq!(keep.contacts(&vendor), bring.contacts(&vendor));
    assert_eq!(keep.whose(&vendor), bring.whose(&vendor));
}
