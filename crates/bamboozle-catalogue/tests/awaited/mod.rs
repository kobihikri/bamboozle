//! The awaiting row of the acquisition suite: a file the person has to
//! download is waited for, and taken as soon as it lands.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::Path;
use std::time::Duration;

use bamboozle_catalogue::{Awaited, Bring, Fetch};
use bamboozle_run::{Acquisition, Answer, Package};

use crate::brought::{folder, kept, vendor, PAGE};
use crate::{PACKAGE, PACKAGE_NAME};

/// How many looks a person goes on for before they stop the wait.
const LOOKS: u8 = 5;
const ONE: u8 = 1;

/// What one wait came to: the answer, the pages opened, the looks left.
type Waited = (Answer<Package>, Vec<String>, u8);

/// Waits with this strategy; at each look `lands` may lay the file.
fn waited(had: &dyn Acquisition, lands: &dyn Fn(u8)) -> Waited {
    let (opened, left) = (RefCell::new(Vec::new()), Cell::new(LOOKS));
    let open = |page: &str| opened.borrow_mut().push(page.to_string());
    let go_on = || {
        lands(left.get());
        let more = left.get().checked_sub(ONE);
        left.set(more.unwrap_or_default());
        more.is_some()
    };
    let made = Awaited::over(had, &open, &go_on).package(&vendor(PAGE));
    (made, opened.take(), left.get())
}

/// Lays an empty file at the first two looks, as a browser does that has only
/// begun, and the whole one at each after them.
fn landing(downloads: &Path, look: u8) {
    if look >= LOOKS - ONE {
        let begun = fs::write(downloads.join(PACKAGE_NAME), []);
        assert!(begun.is_ok(), "the file is begun: {begun:?}");
    } else {
        kept(downloads, PACKAGE_NAME, false);
    }
}

// contract: ACQ-13
#[test]
fn a_missing_download_is_awaited_and_taken_when_it_is_whole() {
    let downloads = folder("await-lands");
    let bring = Bring::looking_in(downloads.clone());

    let (made, opened, left) = waited(&bring, &|look| landing(&downloads, look));

    let bytes = made.ok().map(|(package, _)| package.bytes);
    assert_eq!(bytes.as_deref(), Some(PACKAGE.as_bytes()));
    assert_eq!(opened, [PAGE], "its page is opened, once");
    assert_eq!(left, ONE, "and nothing is waited for after that");
}

// contract: ACQ-13
#[test]
fn a_missing_download_is_awaited_until_the_person_stops() {
    let bring = Bring::looking_in(folder("await-stopped"));

    let (made, opened, left) = waited(&bring, &|_| ());

    assert_eq!(made.err(), bring.package(&vendor(PAGE)).err());
    assert_eq!(opened, [PAGE], "opened no second time");
    assert_eq!(left, u8::MIN, "every look was had");
}

// contract: ACQ-13
#[test]
fn a_missing_download_is_awaited_only_where_the_person_brings_it() {
    let downloads = folder("await-there");
    kept(&downloads, PACKAGE_NAME, false);

    let (there, unopened, _) = waited(&Bring::looking_in(downloads), &|_| ());
    let fetch = Fetch::within(Duration::ZERO, u64::MIN);
    let (refused, opened, _) = waited(&fetch, &|_| ());

    assert!(there.is_ok() && refused.is_err(), "{there:?} {refused:?}");
    let none = unopened.is_empty() && opened.is_empty();
    assert!(none, "no page is opened");
}

// contract: ACQ-13
#[test]
fn a_missing_download_is_awaited_under_the_ways_of_its_strategy() {
    let downloads = folder("await-ways");
    kept(&downloads, PACKAGE_NAME, true);
    let (bring, vendor) = (Bring::looking_in(downloads), vendor(PAGE));
    let (open, go_on) = (|_: &str| (), || false);

    let awaited = Awaited::over(&bring, &open, &go_on);

    assert_eq!(awaited.folder(&vendor), bring.folder(&vendor));
    assert_eq!(awaited.contacts(&vendor), bring.contacts(&vendor));
    assert_eq!(awaited.whose(&vendor), bring.whose(&vendor));
    let when = awaited.retrieved(&vendor);
    assert!(when.is_some() && when == bring.retrieved(&vendor));
}
