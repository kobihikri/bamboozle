//! What the guided face shows between the choice and the review: FACE-19.

use std::cell::RefCell;
use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Face, Record};
use bamboozle_tui::View;

use crate::{finished, offers, plan, FIRST, FOLDER, GO_AHEAD, LEAVE, SECOND};

/// What the call that gets one ticked filament does, and the port it asks.
const GETS: &str = "preset catalogue";
/// The keys of a person who ticks the first filament, goes on, and leaves.
const GOES_ON: &str = "space enter q";

/// The finished call that got one ticked filament.
fn came() -> Record {
    let (operation, port) = GETS.split_once(' ').unwrap_or_default();
    Record {
        operation,
        port,
        ..finished()
    }
}

// contract: FACE-19
#[test]
fn what_was_ticked_is_counted_from_going_ahead_to_the_review() {
    let counts = RefCell::new(Vec::new());
    let show = |view: &View| counts.borrow_mut().push(view.getting);
    let keys = RefCell::new(GOES_ON.split_whitespace());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);

    face.choose(&offers(), &[]);
    face.show(&finished());
    face.show(&came());
    face.review(&plan(), Path::new(FOLDER));

    let (none_yet, one) = (Some((FIRST, SECOND)), Some((SECOND, SECOND)));
    let last = [none_yet, none_yet, one, None];
    assert!(counts.borrow().ends_with(&last), "{counts:?}");
}

// contract: FACE-19
#[test]
fn nothing_is_counted_when_nothing_has_to_be_got() {
    let counts = RefCell::new(Vec::new());
    let show = |view: &View| counts.borrow_mut().push(view.getting);
    let key = || GO_AHEAD.to_string();

    let ticks = Guided::new(&show, &key).choose(&offers(), &[]);

    assert_eq!(ticks.map(|ticks| ticks.len()), Some(FIRST));
    assert!(counts.borrow().iter().all(Option::is_none));
}
