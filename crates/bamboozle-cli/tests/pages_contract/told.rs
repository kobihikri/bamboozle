//! What the work and its result tell in words and figures: PAG-14, PAG-15
//! and PAG-19.

use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Face, Fate, Outcome, Record, State};
use bamboozle_tui::{Manner, Page};

use crate::work::{outcome, plan, WRITING};
use crate::{pressing, FIRST, LEAVE, SECOND};

/// The keys that approve, move down the result and leave.
const APPROVE: &str = "enter down q";
/// How the last row ends while the first change is in hand, and the second.
const SO_FAR: [&str; 2] = ["0 of 2", "1 of 2"];
/// What the review and the result count.
const PLANNED: &str = "remove 2";
const ENDED: [&str; 2] = ["1 done", "1 failed"];
const STOP: &str = "esc stop";
const UNWRITTEN: &str = "nothing was written";
const UNCHANGED: &str = "your own Bambu Studio was not changed";

/// The pages of a run that writes one of two changes, from the review on.
fn worked() -> Vec<Page> {
    let (operation, port) = WRITING.split_once(' ').unwrap_or_default();
    let wrote = Record {
        port,
        operation,
        answered: true,
        ..Record::default()
    };
    let (_, pages) = pressing(APPROVE, |face| {
        face.review(&plan(), Path::new(LEAVE));
        face.show(&wrote);
        face.result(&outcome());
    });
    pages
}

// contract: PAG-14
#[test]
fn the_last_row_tells_how_far_the_work_is() {
    let mut pages = worked();
    let result = pages.pop().unwrap_or_default();
    pages.retain(|page| page.path != result.path);
    let review = pages.remove(FIRST);

    let ends = pages.iter().zip(SO_FAR);
    let ends = ends.filter(|(page, so_far)| page.status.ends_with(so_far));
    let cursors: Vec<usize> = pages.iter().map(|page| page.cursor).collect();
    assert_eq!(ends.count(), pages.len(), "each tells its count");
    assert_eq!(cursors, [FIRST, SECOND], "the change in hand");
    assert!(pages
        .iter()
        .all(|page| page.keys.len() == SECOND && page.keys[FIRST].starts_with(STOP)));
    assert!(review.status.contains(PLANNED));
    assert!(ENDED.iter().all(|count| result.status.contains(count)));
}

/// Whether the result of a run all done, shown in this manner, says so.
fn says(manner: Manner, words: &str) -> bool {
    let done = Outcome {
        ended: State::Done,
        failed: Vec::new(),
        fates: vec![Fate::Done; plan().changes.len()],
        ..outcome()
    };
    let shown = |face: Guided| face.shown_as(manner).result(&done);
    let (_, pages) = pressing(LEAVE, shown);
    let mut told = pages.iter().flat_map(|page| page.details.iter());
    told.any(|(_, what)| what.contains(words))
}

// contract: PAG-15
#[test]
fn the_result_of_a_dry_run_says_nothing_was_written() {
    let dry = Manner {
        dry_run: true,
        ..Manner::default()
    };

    let said = [dry, Manner::default()].map(|manner| says(manner, UNWRITTEN));

    assert_eq!(said, [true, false]);
}

// contract: PAG-19
#[test]
fn the_result_says_whose_studio_was_left_alone() {
    let elsewhere = Manner {
        elsewhere: true,
        ..Manner::default()
    };

    let said = [elsewhere, Manner::default()].map(|manner| says(manner, UNCHANGED));

    assert_eq!(said, [true, false]);
}
