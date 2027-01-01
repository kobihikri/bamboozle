//! What a filament's row says before anything is ticked: PAG-29.

use bamboozle_cli::Guided;
use bamboozle_run::Face;

use super::filaments::offers;
use super::{pressing, FIRST, LEAVE, SECOND, THIRD};

/// What the rows say: of a filament in two sizes, of one in one size.
const SAID: [&str; 2] = ["2 sizes", "0.95 mm"];
const ONLY: &str = "0.95";

// contract: PAG-29
#[test]
fn a_row_counts_the_sizes_of_its_filament() {
    let mut offers = offers();
    offers.truncate(SECOND);
    let mut one = offers[FIRST].clone();
    one.material = ONLY.to_string();
    one.nozzles = vec![ONLY.to_string()];
    offers.push(one);

    let (_, pages) = pressing(LEAVE, |face: Guided| face.choose(&offers, &[]));

    let listed = pages.first().cloned().unwrap_or_default();
    let notes = [SECOND, THIRD].map(|row| listed.items[row].note.clone());
    assert_eq!(notes, SAID);
}
