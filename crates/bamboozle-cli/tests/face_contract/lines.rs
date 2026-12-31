//! One line a filament from the approval to the result: clause FACE-24.

use std::cell::RefCell;
use std::path::Path;

use bamboozle_cli::Guided;
use bamboozle_run::{Face, Fate, Outcome, Record, State};
use bamboozle_tui::{Stands, View};

use crate::{finished, outcome, plan, BYTES, FIRST, FOLDER, GO_AHEAD, LEAVE, SECOND, WHY};

/// The calls that have a filament's file and that write a change, in the
/// order a run makes them.
const CALLS: &str = "catalogue.preset writer.apply";
const WITHIN: char = '.';

/// The finished calls that add one filament.
fn adding() -> Vec<Record> {
    let calls = CALLS.split_whitespace();
    let calls = calls.filter_map(|call| call.split_once(WITHIN));
    let made = calls.map(|(port, operation)| Record {
        port,
        operation,
        ..finished()
    });
    made.collect()
}

/// How the lines stand after each view shown, repeats left out, for a
/// person who approves the plan and then leaves, while the work is told.
fn stood(work: &[Record], ended: &Outcome) -> (Vec<Vec<Stands>>, View) {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new([GO_AHEAD, LEAVE].into_iter());
    let key = || keys.borrow_mut().next().unwrap_or(LEAVE).to_string();
    let face = Guided::new(&show, &key);
    face.review(&plan(), Path::new(FOLDER));
    work.iter().for_each(|record| face.show(record));
    face.result(ended);
    let mut views = views.take();
    let last = views.last().cloned().unwrap_or_default();
    views.retain(|view| view.state != State::Reviewing);
    let stands = |view: &View| view.work.iter().map(|work| work.stands).collect();
    let mut stood: Vec<Vec<Stands>> = views.iter().map(stands).collect();
    stood.dedup();
    (stood, last)
}

// contract: FACE-24
#[test]
fn the_work_keeps_one_line_a_filament_until_a_key() {
    let (stood, last) = stood(&adding(), &outcome());

    let expected = [
        [Stands::Getting, Stands::Waiting],
        [Stands::Writing, Stands::Waiting],
        [Stands::Done, Stands::Writing],
        [Stands::Done, Stands::Failed],
    ];
    let [added, removed] = [FIRST, SECOND].map(|place| last.work[place].clone());
    assert_eq!(stood, expected);
    assert!(!added.name.contains('@'), "the filament's own name");
    assert_eq!((added.bytes, added.removes), (BYTES, false));
    assert_eq!((removed.reason.as_str(), removed.removes), (WHY, true));
    assert!(last.failed.is_empty(), "each reason is on its own line");
}

// contract: FACE-24
#[test]
fn a_file_refused_fails_its_line_and_the_next_begins() {
    let refused = Record {
        answered: false,
        reason: Some(WHY.to_string()),
        ..adding().swap_remove(FIRST)
    };
    let (_, refusal) = outcome().failed.swap_remove(FIRST);
    let left = Outcome {
        fates: vec![Fate::NotTried; plan().changes.len()],
        failed: vec![(FOLDER.to_string(), refusal)],
        ..outcome()
    };

    let (stood, last) = stood(&[refused], &left);

    assert_eq!(stood[SECOND], [Stands::Failed, Stands::Writing]);
    assert!(last.work.iter().all(|work| work.stands == Stands::NotTried));
    assert_eq!(
        last.failed.len(),
        SECOND,
        "no change of the plan: told apart"
    );
}
