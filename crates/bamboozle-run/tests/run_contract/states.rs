//! The states a run visits: clauses RUN-1 to RUN-5.

use bamboozle_run::{Offer, State, Task, Tick, Verdict};

use crate::support::script::{self, Script};
use crate::support::script_face::{ANNOUNCE, CHOOSE, REVIEW};
use crate::support::script_studio::APPLY;
use crate::support::script_vendor::{preset_name, PACKAGE};

const USUAL_NOZZLE: &str = "0.4 mm";
const FIRST: usize = 0;
const SECOND: usize = 1;

/// The states of a run that reviews, goes back, reviews again and leaves.
const THERE_AND_BACK: [State; 7] = [
    State::Starting,
    State::Looking,
    State::Choosing,
    State::Reviewing,
    State::Choosing,
    State::Reviewing,
    State::Left,
];

/// A world whose vendor offers two filaments for one printer.
fn two_offers() -> Script {
    let offer = |material: &str| Offer {
        printer: "Stand-in Printer".to_string(),
        material: material.to_string(),
        family: "Stand-in family".to_string(),
        nozzles: vec![USUAL_NOZZLE.to_string()],
    };
    Script {
        offers: vec![offer("Matte"), offer("Silk")],
        ..Script::default()
    }
}

fn tick(offer: usize) -> Vec<Tick> {
    let nozzle = USUAL_NOZZLE.to_string();
    vec![Tick { offer, nozzle }]
}

// contract: RUN-2
#[test]
fn going_back_from_review_returns_to_choosing_with_the_ticks_kept() {
    let world = two_offers();
    world.choices.replace([tick(FIRST), tick(SECOND)].into());
    world
        .verdicts
        .replace([Verdict::Back, Verdict::Quit].into());

    let outcome = world.run(&Task::default());

    let named = |offer: &Offer| preset_name(offer, USUAL_NOZZLE);
    let names: Vec<String> = world.offers.iter().map(named).collect();
    let said = world.said();
    let reviewed = said.iter().filter(|call| names.contains(call));
    assert_eq!(reviewed.cloned().collect::<Vec<_>>(), names);
    assert_eq!(outcome.visited, THERE_AND_BACK);
}

// contract: RUN-3
#[test]
fn a_run_left_at_review_ends_left_and_writes_nothing() {
    let world = two_offers();
    world.choices.replace([tick(FIRST)].into());

    let outcome = world.run(&Task::default());

    let said = world.said();
    assert_eq!(outcome.ended, State::Left);
    assert!(said.iter().any(|call| call == REVIEW));
    assert!(!said.iter().any(|call| call == APPLY));
}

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
