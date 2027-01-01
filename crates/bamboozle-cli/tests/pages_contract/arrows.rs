//! Left and Right on every page: PAG-20.

use std::path::Path;

use bamboozle_run::{Chosen, Face, Verdict};

use crate::work::plan;
use crate::{makers, pressing, DOWN_AND_UP, LEAVE, TO_THE_SECOND};

/// The keys that go a level in and a level back, and the arrow of each.
const SPELLED: &str = "enter=right esc=left";
/// Right, which approves nothing, then Left.
const IN_AND_BACK: &str = "right left";

/// The same walk with the arrows alone.
fn by_arrows(keys: &str) -> String {
    let spelled = SPELLED.split(' ').filter_map(|both| both.split_once('='));
    spelled.fold(keys.to_string(), |keys, (key, arrow)| {
        keys.replace(key, arrow)
    })
}

// contract: PAG-20
#[test]
fn the_arrows_go_in_and_back_as_far_as_the_places_go() {
    for keys in [DOWN_AND_UP, TO_THE_SECOND] {
        let named = pressing(keys, |face| face.ask(&makers()));
        let arrows = pressing(&by_arrows(keys), |face| face.ask(&makers()));

        assert_eq!(arrows, named);
    }
}

// contract: PAG-20
#[test]
fn the_arrows_go_back_from_a_list_and_a_review_and_approve_nothing() {
    let (listed, _) = pressing(IN_AND_BACK, |face| face.choose(&[], &[]));
    let folder = Path::new(LEAVE);
    let (reviewed, _) = pressing(IN_AND_BACK, |face| face.review(&plan(), folder));

    assert_eq!((listed, reviewed), (Chosen::Back, Verdict::Back));
}
