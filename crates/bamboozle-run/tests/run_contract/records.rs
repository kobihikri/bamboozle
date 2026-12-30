//! What a run records of its calls: clauses RUN-9 to RUN-11, CLK-1 and CLK-2.

use std::path::PathBuf;

use bamboozle_run::{Files, Record, State, Task, Verdict};

use crate::states::{tick, two_offers, FIRST};
use crate::support::script::{self, Script, STEP};
use crate::support::script_studio::APPLY;
use crate::support::script_vendor::{HOST, PACKAGE, PACKAGE_BYTES};

/// The count of calls made once the first has been.
const FIRST_CALL: usize = 1;

/// The ports whose calls are recorded; the face is not one of them.
const RECORDED: [&str; 5] = [
    "locator.",
    "acquisition.",
    "catalogue.",
    "recorder.",
    "writer.",
];

/// A whole run with one change approved: every port is asked something.
fn whole_run() -> Script {
    let world = two_offers();
    world.choices.replace([tick(FIRST)].into());
    world.verdicts.replace([Verdict::Approved].into());
    world.run(&Task::default());
    world
}

/// The call a record stands for, spelled as the stand-in logs its calls.
fn spelled(record: &Record) -> String {
    [record.port, record.operation].join(".")
}

// contract: RUN-9, RUN-11
#[test]
fn every_port_call_leaves_one_record_in_call_order() {
    let world = whole_run();

    let said = world.said();
    let to_a_port = |call: &&String| RECORDED.iter().any(|port| call.starts_with(port));
    let made: Vec<&String> = said.iter().filter(to_a_port).collect();
    let kept: Vec<String> = world.kept.borrow().iter().map(spelled).collect();
    assert_eq!(kept.iter().collect::<Vec<_>>(), made);
    assert_eq!(*world.shown.borrow(), *world.kept.borrow());
    assert!(world
        .kept
        .borrow()
        .iter()
        .all(|record| record.strategy == script::STRATEGY));
}

// contract: RUN-11
#[test]
fn the_face_is_shown_each_record_as_it_is_made() {
    let world = whole_run();

    let said = world.said();
    let to_a_port = |call: &&String| RECORDED.iter().any(|port| call.starts_with(port));
    let made_by = |logged: &usize| said[..*logged].iter().filter(to_a_port).count();
    let after: Vec<usize> = world.shown_after.borrow().iter().map(made_by).collect();
    let each_in_turn: Vec<usize> = (FIRST_CALL..=after.len()).collect();
    assert_eq!(after, each_in_turn);
    assert_eq!(*world.shown.borrow(), *world.kept.borrow());
}

// contract: RUN-9
#[test]
fn a_record_that_cannot_be_kept_fails_the_run() {
    let world = Script {
        no_audit: true,
        ..Script::default()
    };

    let outcome = world.run(&Task::default());

    let reasons = outcome.failed.iter().map(|(_, refusal)| &refusal.reason);
    assert_eq!(outcome.ended, State::Failed);
    assert_eq!(reasons.collect::<Vec<_>>(), [script::NO_AUDIT]);
}

// contract: RUN-10, CLK-1, CLK-2
#[test]
fn a_record_carries_the_clocks_microseconds_and_the_calls_bytes() {
    let world = whole_run();

    let kept = world.kept.borrow();
    let fetched = kept.iter().find(|record| spelled(record) == PACKAGE);
    assert!(kept.iter().all(|record| record.micros == STEP));
    assert_eq!(fetched.map(|record| record.bytes), Some(PACKAGE_BYTES));
}

// contract: RUN-17
#[test]
fn a_record_carries_what_its_call_touched() {
    let world = whole_run();

    let kept = world.kept.borrow();
    let of = |call: &str| kept.iter().find(|record| spelled(record) == call);
    let fetched = of(PACKAGE).cloned().unwrap_or_default();
    let wrote = of(APPLY).cloned().unwrap_or_default();
    let placed = |file: &PathBuf| file.starts_with(script::FOLDER);
    assert_eq!(fetched.source, HOST);
    assert_eq!(fetched.files, Files::default());
    assert_eq!(wrote.destination, script::FOLDER);
    assert!(wrote.files.created.iter().any(placed));
    assert!(wrote.bytes > script::NO_BYTES);
    assert_eq!(
        (wrote.written, fetched.written),
        (wrote.bytes, script::NO_BYTES)
    );
}

// contract: RUN-10
#[test]
fn a_failed_call_is_recorded_as_failed_with_its_reason() {
    let world = Script {
        no_studio: true,
        ..Script::default()
    };

    world.run(&Task::default());

    let kept = world.kept.borrow();
    let reasons: Vec<Option<&str>> = kept.iter().map(|record| record.reason.as_deref()).collect();
    assert_eq!(reasons, [Some(script::NO_STUDIO)]);
    assert!(kept.iter().all(|record| !record.answered));
    assert!(kept.iter().all(|record| record.bytes == script::NO_BYTES));
}
