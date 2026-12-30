//! What both ways of arriving say of the files, and where a refused
//! fetch sends the person.

use crate::brought::PAGE;
use crate::{fetched, Vendor, ELSEWHERE, FORBIDDEN, PACKAGE_NAME, PATIENT, ROOMY};
use bamboozle_catalogue::{Bring, Fetch};
use bamboozle_run::Acquisition;
use std::net::Ipv4Addr;
use std::path::PathBuf;

/// What the shared sentence says of the files.
const OWNED: [&str; 2] = ["own site", "belong to"];

// contract: ACQ-7
#[test]
fn both_strategies_say_the_same_manufacturer_sentence() {
    let (page, hosts) = (PAGE.to_string(), Vec::new());
    let vendor = Vendor { page, hosts };

    let fetch = Fetch::within(PATIENT, ROOMY).whose(&vendor);
    let bring = Bring::looking_in(PathBuf::new()).whose(&vendor);

    assert_eq!(fetch, bring, "one wording for both");
    let said = OWNED.iter().all(|words| fetch.contains(words));
    assert!(said, "whose the files are: {fetch:?}");
    assert!(fetch.contains(ELSEWHERE) && fetch.contains(PAGE));
}

// contract: ACQ-8
#[test]
fn a_refused_fetch_names_bring_as_the_way_on() {
    let (made, _) = fetched((PATIENT, ROOMY), (FORBIDDEN, &[], FORBIDDEN));

    let refused = made.err();
    let way_on = refused
        .and_then(|refused| refused.way_on)
        .unwrap_or_default();
    let site = Ipv4Addr::LOCALHOST.to_string();
    assert!(way_on.contains(PACKAGE_NAME), "the file: {way_on:?}");
    assert!(way_on.contains(&site), "and its page: {way_on:?}");
}
