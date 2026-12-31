//! The less travelled paths of a run: clauses RUN-5, RUN-6, RUN-16, RUN-19
//! and RUN-20.

use bamboozle_run::{Fate, Refusal, State, Task, Verdict};

use crate::states::{name_of, tick, two_offers, FIRST, SECOND};
use crate::support::script::Script;
use crate::support::script_face::REVIEW;
use crate::support::script_studio::{APPLY, NO_VERIFY};
use crate::support::script_vendor::{NO_PRESET, PRESET, VENDOR};

/// A filament installed once that no vendor offers now; its name ends as
/// an offered one does, a word apart.
const RETIRED: &str = "Stand-in Filaments Semi-Matte @Stand-in Printer 0.4 mm nozzle";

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
    let mut world = approving();
    let unticked = name_of(&world, SECOND);
    world.installed = vec![unticked.clone()];

    let outcome = world.run(&Task::default());

    let wanted = [name_of(&world, FIRST), unticked.clone()];
    let said = world.said();
    let approved = said.iter().position(|call| call == REVIEW);
    let removed = said.iter().rposition(|call| *call == unticked);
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

// contract: RUN-19
#[test]
fn installed_already_a_ticked_filament_is_neither_asked_for_nor_changed() {
    let now = name_of(&two_offers(), FIRST);
    let bare = now.trim_start_matches(VENDOR).trim_start().to_string();
    for name in [now, bare] {
        let mut world = approving();
        world.installed = vec![name.clone()];

        let outcome = world.run(&Task::default());

        let asked = world.said().iter().any(|call| call == PRESET);
        assert!(outcome.plan.changes.is_empty(), "nothing to do: {name}");
        assert!(!asked, "its preset is not fetched: {name}");
        assert_eq!(outcome.ended, State::Done);
    }
}

// contract: RUN-20
#[test]
fn installed_already_and_offered_by_nobody_a_filament_stays() {
    let mut world = approving();
    world.installed = vec![RETIRED.to_string()];

    let outcome = world.run(&Task::default());

    assert_eq!(
        outcome.held,
        [name_of(&world, FIRST)],
        "only what was asked"
    );
    assert_eq!(outcome.ended, State::Done);
}
