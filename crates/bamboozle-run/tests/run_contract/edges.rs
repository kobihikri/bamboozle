//! The less travelled paths of a run: clauses RUN-6, RUN-16, RUN-19,
//! RUN-20 and RUN-24.

use bamboozle_run::{Change, Fate, Outcome, Refusal, State, Task, Verdict};

use crate::states::{name_of, tick, two_offers, FIRST, SECOND};
use crate::support::script::Script;
use crate::support::script_face::REVIEW;
use crate::support::script_studio::{APPLY, NO_VERIFY};
use crate::support::script_vendor::{BODY, NO_PRESET, PRESET, VENDOR};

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

/// A run approved with both filaments ticked, where the vendor refuses the
/// first one's preset.
fn first_refused() -> (Script, Outcome) {
    let mut world = approving();
    let both = [tick(FIRST), tick(SECOND)].concat();
    world.choices.replace([both].into());
    world.no_presets = vec![name_of(&world, FIRST)];
    let outcome = world.run(&Task::default());
    (world, outcome)
}

// contract: RUN-24
#[test]
fn a_preset_is_asked_for_only_after_the_approval() {
    let (world, outcome) = first_refused();

    let said = world.said();
    let place = |call: &str| said.iter().position(|made| made == call);
    let second = name_of(&world, SECOND);
    let written = [PRESET, APPLY, &second];
    let has_file = |change: &Change| match change {
        Change::Add(preset) => preset.body == BODY,
        Change::Remove(_) => false,
    };
    let filled: Vec<bool> = outcome.plan.changes.iter().map(has_file).collect();
    assert!(place(REVIEW) < place(PRESET));
    assert!(said.windows(written.len()).any(|calls| calls == written));
    assert_eq!(filled, [false, true], "the file had is the one written");
}

// contract: RUN-24
#[test]
fn a_preset_refused_after_the_approval_fails_alone() {
    let (world, outcome) = first_refused();

    let names: Vec<&String> = outcome.failed.iter().map(|(name, _)| name).collect();
    assert_eq!(names, [&name_of(&world, FIRST)]);
    assert_eq!(reasons(&outcome.failed), [NO_PRESET]);
    assert_eq!(outcome.held, [name_of(&world, SECOND)]);
    assert_eq!(outcome.ended, State::PartlyDone);
}

// contract: RUN-24
#[test]
fn a_plan_nobody_approves_has_no_preset_asked_for() {
    let world = approving();
    world.verdicts.replace([Verdict::Quit].into());

    let outcome = world.run(&Task::default());

    let asked = world.said().iter().any(|call| call == PRESET);
    assert_eq!((asked, outcome.ended), (false, State::Left));
    assert_eq!(outcome.plan.changes.len(), SECOND, "and it was reviewed");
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
