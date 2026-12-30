//! The less travelled paths of a run: clauses RUN-5, RUN-6 and RUN-16.

use bamboozle_run::{Fate, Refusal, State, Task, Verdict};

use crate::states::{name_of, tick, two_offers, FIRST};
use crate::support::script::Script;
use crate::support::script_face::REVIEW;
use crate::support::script_studio::{APPLY, NO_VERIFY};
use crate::support::script_vendor::NO_PRESET;

const OLD: &str = "Stand-in Filaments Retired @Stand-in Printer 0.4 mm nozzle";

/// A world with the first filament ticked and the plan approved.
fn approving() -> Script {
    let world = two_offers();
    world.choices.replace([tick(FIRST)].into());
    world.verdicts.replace([Verdict::Approved].into());
    world
}

/// The reasons of the failures an outcome names.
fn reasons(failed: &[(String, Refusal)]) -> Vec<&str> {
    let all = failed.iter();
    all.map(|(_, refusal)| refusal.reason.as_str()).collect()
}

// contract: RUN-5
#[test]
fn a_preset_its_vendor_refuses_fails_the_run_before_any_review() {
    let world = Script {
        no_preset: true,
        ..approving()
    };

    let outcome = world.run(&Task::default());

    let said = world.said();
    assert_eq!(outcome.ended, State::Failed);
    assert_eq!(reasons(&outcome.failed), [NO_PRESET]);
    assert!(!said.iter().any(|call| call == REVIEW || call == APPLY));
}

// contract: RUN-6
#[test]
fn an_installed_preset_no_longer_ticked_is_removed_once_approved() {
    let world = Script {
        installed: vec![OLD.to_string()],
        ..approving()
    };

    let outcome = world.run(&Task::default());

    let wanted = [name_of(&world, FIRST), OLD.to_string()];
    let said = world.said();
    let approved = said.iter().position(|call| call == REVIEW);
    let removed = said.iter().rposition(|call| call == OLD);
    assert!(approved < removed);
    assert_eq!(outcome.held, wanted);
    assert_eq!(outcome.ended, State::Done);
}

// contract: RUN-16
#[test]
fn a_change_written_but_not_found_ends_the_run_partly_done() {
    let mut world = approving();
    world.lost = vec![name_of(&world, FIRST)];

    let outcome = world.run(&Task::default());

    let names: Vec<&String> = outcome.failed.iter().map(|(name, _)| name).collect();
    assert_eq!(outcome.ended, State::PartlyDone);
    assert_eq!(names, [&name_of(&world, FIRST)]);
    assert!(matches!(outcome.fates[FIRST], Fate::Failed(_)));
    assert!(outcome.held.is_empty());
}

// contract: RUN-16
#[test]
fn a_verify_the_writer_refuses_holds_nothing_and_names_its_reason() {
    let world = Script {
        no_verify: true,
        ..approving()
    };

    let outcome = world.run(&Task::default());

    assert_eq!(outcome.ended, State::PartlyDone);
    assert!(reasons(&outcome.failed).contains(&NO_VERIFY));
    assert!(outcome.held.is_empty());
}
