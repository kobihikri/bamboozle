//! The carrying row of the acquisition suite: the list that comes with the
//! program answers what the strategy before it could not have.

use std::time::SystemTime;

use bamboozle_catalogue::{Bring, CarriedCatalogue, Carry};
use bamboozle_preset::CatalogueSource;
use bamboozle_run::Acquisition;

use crate::brought::{folder, kept, vendor, PAGE};
use crate::{ELSEWHERE, PACKAGE, PACKAGE_NAME};

/// The copy the program carries.
fn copy() -> &'static [u8] {
    include_bytes!("../../../../data/polymaker/presets.zip")
}

/// A carried copy, made long ago, behind a bring from this folder; and that
/// bring on its own.
fn carrying(name: &str, archive: &'static [u8]) -> (Bring, Carry) {
    let downloads = folder(name);
    let held = CarriedCatalogue::of(archive);
    let bring = Box::new(Bring::looking_in(downloads.clone()));
    let carry = Carry::behind(bring, (held, SystemTime::UNIX_EPOCH));
    (Bring::looking_in(downloads), carry)
}

// contract: ACQ-14
#[test]
fn a_carried_list_answers_when_no_other_can_be_had() {
    let ((_, carry), vendor) = (carrying("carry-alone", copy()), vendor(PAGE));

    let made = carry.package(&vendor);

    let (package, moved) = made.unwrap_or_else(|refused| panic!("refused: {refused:?}"));
    let index = CarriedCatalogue::of(copy()).index();
    assert_eq!(index.as_ref(), Ok(&package.bytes), "the list itself");
    assert_eq!(usize::try_from(moved).ok(), Some(package.bytes.len()));
    assert!(package.source.contains(ELSEWHERE), "said: {package:?}");
    assert_eq!(carry.retrieved(&vendor), Some(SystemTime::UNIX_EPOCH));
}

// contract: ACQ-14
#[test]
fn a_carried_list_answers_behind_the_strategy_before_it() {
    let ((bring, carry), vendor) = (carrying("carry-behind", copy()), vendor(PAGE));
    let downloads = bring.folder(&vendor).unwrap_or_default();
    kept(&downloads, PACKAGE_NAME, false);

    let made = carry.package(&vendor).map(|(package, _)| package.bytes);

    assert_eq!(made.ok().as_deref(), Some(PACKAGE.as_bytes()), "not it");
    assert_eq!(carry.retrieved(&vendor), bring.retrieved(&vendor));
    assert_eq!(carry.folder(&vendor), bring.folder(&vendor));
    assert_eq!(carry.contacts(&vendor), bring.contacts(&vendor));
    assert_eq!(carry.whose(&vendor), bring.whose(&vendor));
}

// contract: ACQ-14
#[test]
fn a_carried_list_answers_nothing_it_does_not_hold() {
    let (bring, carry) = carrying("carry-empty", PACKAGE.as_bytes());
    let vendor = vendor(PAGE);

    let refused = carry.package(&vendor).err();

    assert!(refused.is_some() && refused == bring.package(&vendor).err());
}

// contract: ACQ-16
#[test]
fn a_carried_package_is_the_very_archive_carried() {
    let (bring, _) = carrying("carry-whole", copy());
    let held = CarriedCatalogue::whole(copy());
    let carry = Carry::behind(Box::new(bring), (held, SystemTime::UNIX_EPOCH));

    let made = carry
        .package(&vendor(PAGE))
        .map(|(package, _)| package.bytes);

    assert!(made.is_ok_and(|bytes| bytes == copy()), "whole, as carried");
}
