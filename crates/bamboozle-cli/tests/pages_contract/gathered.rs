//! Who published a manufacturer's files, as its row tells it: PAG-18.

use bamboozle_cli::{Guided, Known};
use bamboozle_run::Face;

use crate::{makers, pressing, BROUGHT, FETCHED};

const SOMEBODY: &str = "Somebody Who Gathers";
const NOT_ITS_OWN: &str = "tuned profiles";

/// What the row of the first manufacturer says in its details, when the
/// files of this one were published by somebody else.
fn told(maker: &str) -> String {
    let known = || Known {
        gathered: vec![(maker.to_string(), SOMEBODY.to_string())],
        ..Known::default()
    };
    let (_, pages) = pressing("enter enter", |face: Guided| {
        face.knowing(&known).ask(&makers())
    });
    let details = pages.last().map(|page| page.details.clone());
    let said = details.unwrap_or_default().into_iter();
    said.map(|(_, what)| what).collect()
}

// contract: PAG-18
#[test]
fn a_page_says_who_published_what_is_not_the_manufacturers() {
    let [gathered, own] = [FETCHED, BROUGHT].map(told);

    let says = |said: &String| [SOMEBODY, NOT_ITS_OWN].map(|words| said.contains(words));
    assert_eq!(says(&gathered), [true, true], "both of it: {gathered}");
    assert_eq!(says(&own), [false, false], "neither of this: {own}");
}
