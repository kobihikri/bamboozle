//! Looks that do not find everything: clauses RUN-5 and RUN-21.

use bamboozle_run::{State, Task, Verdict};

use crate::states::{name_of, tick, two_offers, FIRST};
use crate::support::script::{Script, FIND};
use crate::support::script_face::{CHOOSE, RETRY};
use crate::support::script_vendor::NO_PACKAGE;

const BOTH_LOOKS: usize = 2;
const ONE_MORE: usize = 1;
const ASKED_ONCE: usize = 1;

/// The first states of a run whose first look fails and whose second finds.
const LOOKED_AGAIN: [State; 6] = [
    State::Starting,
    State::Asking,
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

/// A world of two vendors, each package missing or there as told, whose
/// person ticks the first filament offered and approves.
fn two_vendors(missing: &[bool]) -> Script {
    let world = Script {
        beside: ONE_MORE,
        ..two_offers()
    };
    world.missing.replace(missing.iter().copied().collect());
    world.choices.replace([tick(FIRST)].into());
    world.verdicts.replace([Verdict::Approved].into());
    world
}

// contract: RUN-21
#[test]
fn a_vendor_whose_package_is_missing_is_passed_over_with_its_reason() {
    let world = two_vendors(&[true, false]);

    let outcome = world.run(&Task::default());

    let shown = world.shown.borrow();
    let mut whys = shown.iter().filter(|record| !record.answered);
    assert_eq!(outcome.ended, State::Done);
    assert_eq!(outcome.held, [name_of(&world, FIRST)], "from the other");
    assert!(whys.any(|record| record.reason.as_deref() == Some(NO_PACKAGE)));
}

// contract: RUN-21
#[test]
fn a_run_with_every_vendor_passed_over_ends_failed_with_the_reason() {
    let world = two_vendors(&[true, true]);

    let outcome = world.run(&Task::default());

    let why = outcome.failed.first().map(|(_, why)| why.reason.as_str());
    assert_eq!(outcome.ended, State::Failed);
    assert_eq!(why, Some(NO_PACKAGE));
    assert!(!world.said().iter().any(|call| call == CHOOSE));
}
