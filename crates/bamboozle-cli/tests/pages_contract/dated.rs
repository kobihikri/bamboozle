//! When a manufacturer's list was retrieved, as its page says it: PAG-17.

use bamboozle_cli::{Guided, Known};
use bamboozle_run::Face;

use crate::{makers, pressing, BROUGHT, FETCHED};

/// This moment, and one two days before it.
const NOW: u64 = 1_798_000_000;
const BEFORE: u64 = 1_797_827_200;

/// What the page of the first manufacturer says in its details, when the
/// list of this one was retrieved then.
fn told(maker: &str, then: u64) -> String {
    let known = || Known {
        lists: vec![(maker.to_string(), then)],
        now: NOW,
        ..Known::default()
    };
    let (_, pages) = pressing("enter enter enter", |face: Guided| {
        let face = face.knowing(&known);
        let about = face.ask(&makers());
        (about, face.choose(&[], &[]))
    });
    let details = pages.last().map(|page| page.details.clone());
    let said = details.unwrap_or_default().into_iter();
    said.map(|(_, what)| what).collect()
}

// contract: PAG-17
#[test]
fn a_list_says_when_it_was_retrieved() {
    let [fresh, copy] = [NOW, BEFORE].map(|then| told(FETCHED, then));
    let another = told(BROUGHT, NOW);

    assert!(fresh.contains("just now"), "retrieved now: {fresh:?}");
    assert!(copy.contains("2 days ago"), "retrieved before: {copy:?}");
    let named = [&fresh, &copy].map(|said| said.contains("copy"));
    assert_eq!(named, [false, true], "and only that one is a copy");
    assert!(another.is_empty(), "of its own list alone: {another:?}");
}
