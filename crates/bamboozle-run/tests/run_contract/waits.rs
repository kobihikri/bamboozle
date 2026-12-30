//! Waiting for Bambu Studio to be closed: clause RUN-4.

use bamboozle_run::{State, Task, Verdict};

use crate::states::{tick, two_offers, FIRST};
use crate::support::script::IS_RUNNING;
use crate::support::script_face::CLOSE;
use crate::support::script_studio::APPLY;

const TWICE: usize = 2;
const ONE_ASK: usize = 1;

/// How often the run made one call.
fn count(said: &[String], call: &str) -> usize {
    said.iter().filter(|made| *made == call).count()
}

// contract: RUN-4
#[test]
fn a_run_approved_while_studio_runs_waits_until_it_is_closed() {
    let world = two_offers();
    world.choices.replace([tick(FIRST)].into());
    world.verdicts.replace([Verdict::Approved].into());
    world.running.replace([true, true, false].into());

    let outcome = world.run(&Task::default());

    let said = world.said();
    let place = |call: &str| said.iter().position(|made| made == call);
    let last_look = said.iter().rposition(|made| made == IS_RUNNING);
    assert_eq!(count(&said, CLOSE), TWICE);
    assert!(last_look < place(APPLY));
    assert!(outcome.visited.contains(&State::WaitingForStudio));
    assert_eq!(outcome.ended, State::Done);
}

// contract: RUN-4
#[test]
fn leaving_the_wait_writes_nothing() {
    let world = two_offers();
    world.choices.replace([tick(FIRST)].into());
    world.verdicts.replace([Verdict::Approved].into());
    world.running.replace([true].into());

    let outcome = world.run(&Task::default());

    let said = world.said();
    assert_eq!(count(&said, CLOSE), ONE_ASK);
    assert_eq!(count(&said, APPLY), usize::MIN);
    assert_eq!(outcome.ended, State::Left);
}
