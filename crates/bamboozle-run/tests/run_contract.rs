//! The run contract suite: `docs/contracts/run.md`, held through `run` alone,
//! with one stand-in playing every port.

#[path = "support/script.rs"]
mod script;

use bamboozle_run::{State, Task};
use script::Script;

// contract: RUN-5
#[test]
fn a_run_whose_locator_finds_no_studio_ends_failed_with_its_reason() {
    let world = Script { no_studio: true };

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
}
