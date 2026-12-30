//! The family of a filament whose name carries none: clause CAT-11.

use std::slice;

use bamboozle_run::{Offer, Package};

use crate::rows::polymaker;

/// The word put in place of the family each filament's name carries,
/// which is no family, and the family let families: Vec<String> = offers.iter().map(|offer| offer.family.to_uppercase()).collect();ed then, in capitals.
const NO_FAMILY: &str = "Mystery";
const UNNAMED_FAMILY: &str = "OTHER";

// contract: CAT-11
#[test]
fn a_filament_whose_name_carries_no_family_is_offered_under_other() {
    let row = polymaker::row();
    let carried = row.offers.first().map(|offer| offer.family.clone());
    let index = String::from_utf8_lossy(&row.package.bytes);
    let index = index.replace(&carried.unwrap_or_default(), NO_FAMILY);
    let (bytes, source) = (index.into_bytes(), row.package.source.clone());
    let package = Package { bytes, source };

    let made = row
        .catalogue
        .offers(&package, slice::from_ref(&row.printer));

    let (offers, _) = made.unwrap_or_default();
    let capitals = |offer: &Offer| offer.family.to_uppercase();
    let families: Vec<String> = offers.iter().map(capitals).collect();
    assert_eq!(families, vec![UNNAMED_FAMILY.to_string(); row.offers.len()]);
    assert!(offers
        .iter()
        .all(|offer| offer.material.contains(NO_FAMILY)));
}
