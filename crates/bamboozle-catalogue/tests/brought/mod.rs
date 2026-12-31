//! The bring row of the acquisition suite: a package the person
//! downloaded, found in a folder written here.

use crate::served::{listening, untouched};
use crate::{why, Vendor, PACKAGE, PACKAGE_NAME};
use bamboozle_catalogue::{Bring, Fetch};
use bamboozle_run::Acquisition;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The name a browser gives a second download of the package.
const COPY: &str = "stand-in-presets (1).zip";
const OTHER: &str = "another-vendor.zip";
const STALE: &str = "an older download";
pub const PAGE: &str = "https://stand-in.example/presets/";

/// An empty folder of its own for one test.
pub fn folder(name: &str) -> PathBuf {
    let own = format!("bamboozle-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(own);
    drop(fs::remove_dir_all(&folder));
    let made = fs::create_dir_all(&folder);
    assert!(made.is_ok(), "the folder is made: {made:?}");
    folder
}

/// A file kept in a folder under a name; `old` dates it long ago.
pub fn kept(folder: &Path, name: &str, old: bool) {
    let path = folder.join(name);
    let body = [PACKAGE, STALE][usize::from(old)];
    let written = fs::write(&path, body).and_then(|()| File::options().write(true).open(&path));
    let dated = written.and_then(|file| match old {
        true => file.set_modified(SystemTime::UNIX_EPOCH),
        false => Ok(()),
    });
    assert!(dated.is_ok(), "the file is kept: {dated:?}");
}

/// A vendor publishing its package on a page, naming no host.
pub fn vendor(page: &str) -> Vendor {
    let (page, hosts) = (page.to_string(), Vec::new());
    Vendor { page, hosts }
}

// contract: ACQ-1, ACQ-5, ACQ-9
#[test]
fn bring_finds_the_newest_package_by_its_published_name() {
    let folder = folder("bring-finds");
    kept(&folder, PACKAGE_NAME, true);
    kept(&folder, COPY, false);
    kept(&folder, OTHER, false);

    let made = Bring::looking_in(folder).package(&vendor(PAGE));

    let (package, moved) = made.unwrap_or_else(|refused| panic!("not found: {refused:?}"));
    assert_eq!(package.bytes, PACKAGE.as_bytes(), "the newest one");
    assert!(package.source.ends_with(COPY), "the copy: {package:?}");
    assert_eq!(usize::try_from(moved).ok(), Some(PACKAGE.len()));
}

// contract: ACQ-5
#[test]
fn bring_refuses_naming_the_folder_and_the_page() {
    let folder = folder("bring-refuses");
    kept(&folder, OTHER, false);
    let looked = folder.display().to_string();

    let reason = why(Bring::looking_in(folder).package(&vendor(PAGE)));

    assert!(reason.contains(&looked), "where it looked: {reason:?}");
    assert!(reason.contains(PAGE), "where to download: {reason:?}");
}

// contract: ACQ-11
#[test]
fn the_folder_looked_in_is_answered_for_a_file_that_is_brought_alone() {
    let (folder, vendor) = (PathBuf::from(COPY), vendor(PAGE));

    let brought = Bring::looking_in(folder.clone()).folder(&vendor);
    let fetched = Fetch::within(Duration::ZERO, u64::MIN).folder(&vendor);

    assert_eq!((brought, fetched), (Some(folder), None));
}

// contract: ACQ-6
#[test]
fn bring_never_contacts_the_network() {
    let (site, _, page) = listening();
    let (full, empty) = (folder("bring-offline"), folder("bring-offline-empty"));
    kept(&full, PACKAGE_NAME, false);

    let found = Bring::looking_in(full).package(&vendor(&page));
    let missed = Bring::looking_in(empty).package(&vendor(&page));

    assert!(found.is_ok() && missed.is_err(), "{found:?} {missed:?}");
    assert!(untouched(&site), "nothing was sent to the vendor's site");
}

// contract: ACQ-10
#[test]
fn only_a_fetch_contacts_the_vendors_hosts() {
    let (page, hosts) = (PAGE.to_string(), vec![COPY.to_string()]);
    let vendor = Vendor { page, hosts };

    let brought = Bring::looking_in(PathBuf::new()).contacts(&vendor);
    let fetched = Fetch::within(Duration::ZERO, u64::MIN).contacts(&vendor);

    assert_eq!((brought, fetched), (Vec::new(), vendor.hosts));
}
