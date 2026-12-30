//! The states a run visits: clauses RUN-1 to RUN-5.

use bamboozle_run::{State, Task};

use crate::support::script::{self, Script};
use crate::support::script_face::{ANNOUNCE, CHOOSE};
use crate::support::script_studio::APPLY;
use crate::support::script_vendor::PACKAGE;

// contract: RUN-8
#[test]
fn a_run_tells_whose_files_before_asking_for_them_and_reaches_choosing() {
    let world = Script::default();

    let outcome = world.run(&Task::default());

    let said = world.said();
    let place = |call: &str| said.iter().position(|made| made == call);
    assert!(place(ANNOUNCE).is_some());
    assert!(place(ANNOUNCE) < place(PACKAGE));
    assert!(outcome
        .visited
        .starts_with(&[State::Starting, State::Looking, State::Choosing]));
}

// contract: RUN-3
#[test]
fn a_run_left_while_choosing_ends_left_and_writes_nothing() {
    let world = Script::default();

    let outcome = world.run(&Task::default());

    let said = world.said();
    assert_eq!(outcome.ended, State::Left);
    assert!(said.iter().any(|call| call == CHOOSE));
    assert!(!said.iter().any(|call| call == APPLY));
}

// contract: RUN-5
#[test]
fn a_run_whose_locator_finds_no_studio_ends_failed_with_its_reason() {
    let world = Script {
        no_studio: true,
        ..Script::default()
    };

    let outcome = world.run(&Task::default());

    let reasons: Vec<&str> = outcome
        .failed
        .iter()
        .map(|(_, refusal)| refusal.reason.as_str())
        .collect();
    assert_eq!(outcome.ended, State::Failed);
    assert_eq!(
        outcome.visited,
        [State::Starting, State::Looking, State::Failed]
    );
    assert_eq!(reasons, [script::NO_STUDIO]);
    assert_eq!(world.said(), [script::FIND]);
}
