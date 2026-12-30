//! The states a run visits: clauses RUN-1 to RUN-5.

use bamboozle_run::{State, Task};

use crate::support::script::{self, Script};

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
