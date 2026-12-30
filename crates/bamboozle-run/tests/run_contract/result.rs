//! What a run leaves of its plan and where its audit is kept.

use bamboozle_run::{Fate, Outcome, Recorder, State, Task, Verdict};

use crate::states::{name_of, tick, two_offers, FIRST, SECOND};
use crate::support::script::Script;
use crate::support::script_studio::{APPLY, VERIFY, WRITE_FAILED};

const ONE: usize = 1;
const BOTH: usize = 2;

/// A world with both filaments ticked, where writing the first one fails.
fn first_fails() -> Script {
    let mut world = two_offers();
    world.failing = vec![name_of(&world, FIRST)];
    let both = [tick(FIRST), tick(SECOND)].concat();
    world.choices.replace([both].into());
    world
}

/// How many changes of the outcome met one fate.
fn met(outcome: &Outcome, fate: &Fate) -> usize {
    outcome.fates.iter().filter(|met| *met == fate).count()
}

/// The presets the writer was asked for, in the order it was asked.
fn written(world: &Script) -> Vec<String> {
    let said = world.said();
    let pairs = said.windows(BOTH);
    let asked = pairs.filter(|pair| pair[FIRST] == APPLY);
    asked.map(|pair| pair[SECOND].clone()).collect()
}

// contract: RUN-14
#[test]
fn a_retry_applies_only_the_failed_changes() {
    let world = first_fails();
    world.verdicts.replace([Verdict::Approved].into());
    world.retries.replace([true].into());

    let outcome = world.run(&Task::default());

    let (first, second) = (name_of(&world, FIRST), name_of(&world, SECOND));
    assert_eq!(
        written(&world),
        [first.clone(), second.clone(), first.clone()]
    );
    assert_eq!(outcome.ended, State::Done);
    assert_eq!(outcome.held, [first, second]);
    assert!(outcome.failed.is_empty());
}

// contract: RUN-15
#[test]
fn stopping_finishes_the_change_in_flight_and_counts_the_rest_as_not_tried() {
    let world = two_offers();
    let both = [tick(FIRST), tick(SECOND)].concat();
    world.choices.replace([both].into());
    world.verdicts.replace([Verdict::Approved].into());
    world.stops.replace([true].into());

    let outcome = world.run(&Task::default());

    let verified = world.said().iter().filter(|call| *call == VERIFY).count();
    assert_eq!(written(&world), [name_of(&world, FIRST)]);
    assert_eq!(outcome.fates, [Fate::Done, Fate::NotTried]);
    assert!(outcome.failed.is_empty());
    assert_eq!((verified, outcome.ended), (ONE, State::PartlyDone));
}

// contract: RUN-12
#[test]
fn done_failed_and_not_tried_always_add_up_to_planned() {
    let applied = first_fails();
    applied.verdicts.replace([Verdict::Approved].into());
    let left = first_fails();

    let applied = applied.run(&Task::default());
    let left = left.run(&Task::default());

    let untried = |outcome: &Outcome| met(outcome, &Fate::NotTried);
    let done = met(&applied, &Fate::Done);
    assert_eq!(applied.plan.changes.len(), BOTH);
    assert_eq!(done + applied.failed.len() + untried(&applied), BOTH);
    assert_eq!((done, applied.failed.len()), (ONE, ONE));
    assert_eq!((left.plan.changes.len(), untried(&left)), (BOTH, BOTH));
}

// contract: RUN-13
#[test]
fn one_failed_change_does_not_stop_the_others() {
    let world = first_fails();
    world.verdicts.replace([Verdict::Approved].into());

    let outcome = world.run(&Task::default());

    let tried = world.said().iter().filter(|call| *call == APPLY).count();
    let failures = outcome.failed.iter();
    let failures: Vec<(&str, &str)> = failures
        .map(|(name, refusal)| (name.as_str(), refusal.reason.as_str()))
        .collect();
    assert_eq!(tried, BOTH);
    assert_eq!(outcome.ended, State::PartlyDone);
    assert_eq!(failures, [(name_of(&world, FIRST).as_str(), WRITE_FAILED)]);
    assert_eq!(outcome.fates.last(), Some(&Fate::Done));
}

// contract: RUN-18
#[test]
fn the_outcome_names_the_audit_file() {
    let world = two_offers();

    let outcome = world.run(&Task::default());

    assert_eq!(outcome.audit, Some(world.path()));
}
