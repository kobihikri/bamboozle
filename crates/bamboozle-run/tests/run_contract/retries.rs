//! Trying a failed look again: clause RUN-5.

use bamboozle_run::{State, Task};

use crate::support::script::{Script, FIND};
use crate::support::script_face::RETRY;

const BOTH_LOOKS: usize = 2;
const ASKED_ONCE: usize = 1;

/// The first states of a run whose first look fails and whose second finds.
const LOOKED_AGAIN: [State; 5] = [
    State::Starting,
    State::Looking,
    State::Failed,
    State::Looking,
    State::Choosing,
];

// contract: RUN-5
#[test]
fn a_failed_look_is_tried_again_when_the_face_asks() {
    let world = Script {
        no_studio: true,
        ..Script::default()
    };
    world.retries.replace([true].into());

    let outcome = world.run(&Task::default());

    let said = world.said();
    let count = |call: &str| said.iter().filter(|made| *made == call).count();
    assert_eq!(count(FIND), BOTH_LOOKS);
    assert_eq!(count(RETRY), ASKED_ONCE);
    assert!(outcome.visited.starts_with(&LOOKED_AGAIN));
    assert!(outcome.failed.is_empty());
}
