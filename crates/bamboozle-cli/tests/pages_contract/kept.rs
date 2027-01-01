//! What was ticked, once the person comes back from the review: PAG-23.

use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face};

use crate::filaments::offers;
use crate::pressing;
use crate::work::plan;

const FOLDER: &str = "kept-suite-folder";
/// The keys pressed in the list, on the review and in the list again, and
/// those that choose the same at once: what is ticked is kept, and so is the
/// row; what was only under the cursor is not ticked; and nothing is kept
/// once the plan was approved.
const WALKS: &str = "down space enter left up enter=down space enter|\
    down enter left enter=down enter|\
    enter left down enter=down enter|\
    space enter enter down enter=down enter";

// contract: PAG-23
#[test]
fn back_from_the_review_stands_what_was_ticked() {
    let twice = |face: Guided| {
        face.choose(&offers(), &[]);
        face.review(&plan(), Path::new(FOLDER));
        face.choose(&offers(), &[])
    };
    for (keys, at_once) in WALKS.split('|').filter_map(|walk| walk.split_once('=')) {
        let (again, _) = pressing(keys, twice);
        let (once, _) = pressing(at_once, |face| face.choose(&offers(), &[]));

        assert!(matches!(once, Chosen::Ticks(_)));
        assert_eq!(again, once, "the walk {keys}");
    }
}
