//! What a run writes, and when: clauses RUN-6 and RUN-7.

use bamboozle_run::{Offer, State, Task, Tick, Verdict};

use crate::support::script::Script;
use crate::support::script_face::REVIEW;
use crate::support::script_studio::APPLY;
use crate::support::script_vendor::preset_name;

const WIDE_NOZZLE: &str = "0.6 mm";
const AFTER: usize = 1;

/// The last states of a run whose plan asked for nothing.
const NOTHING_TO_DO: [State; 4] = [
    State::Reviewing,
    State::Applying,
    State::Verifying,
    State::Done,
];

/// A world whose vendor offers two filaments, with the names their presets
/// take at the one nozzle size offered.
fn two_offers() -> (Script, Vec<String>) {
    let offer = |material: &str| Offer {
        printer: "Stand-in Machine".to_string(),
        material: material.to_string(),
        family: "Stand-in kind".to_string(),
        nozzles: vec![WIDE_NOZZLE.to_string()],
    };
    let offers = vec![offer("Tough"), offer("Clear")];
    let named = |offer: &Offer| preset_name(offer, WIDE_NOZZLE);
    let names = offers.iter().map(named).collect();
    let world = Script {
        offers,
        ..Script::default()
    };
    (world, names)
}

/// A tick at the one nozzle size for each offer up to `count`.
fn ticks(count: usize) -> Vec<Tick> {
    let nozzle = || WIDE_NOZZLE.to_string();
    let tick = |offer| Tick {
        offer,
        nozzle: nozzle(),
    };
    (usize::MIN..count).map(tick).collect()
}

// contract: RUN-6
#[test]
fn the_writer_is_called_only_for_changes_the_face_approved() {
    let (world, names) = two_offers();
    world
        .choices
        .replace([ticks(AFTER), ticks(names.len())].into());
    let verdicts = [Verdict::Back, Verdict::Approved];
    world.verdicts.replace(verdicts.into());

    world.run(&Task::default());

    let said = world.said();
    let approved = said.iter().rposition(|call| call == REVIEW);
    let (before, after) = said.split_at(approved.unwrap_or_default());
    let written = names.iter().flat_map(|name| [APPLY, name.as_str()]);
    let shown = names.iter().map(String::as_str);
    let expected: Vec<&str> = [REVIEW].into_iter().chain(shown).chain(written).collect();
    assert!(!before.iter().any(|call| call == APPLY));
    let written = said.iter().filter(|call| *call == APPLY).count();
    assert_eq!(written, names.len());
    assert_eq!(after[..expected.len()], expected);
}

// contract: RUN-7
#[test]
fn an_empty_plan_is_never_applied() {
    let world = Script::default();
    world.choices.replace([Vec::new()].into());
    world.verdicts.replace([Verdict::Approved].into());

    let outcome = world.run(&Task::default());

    assert_eq!(outcome.ended, State::Done);
    assert!(outcome.visited.ends_with(&NOTHING_TO_DO));
    assert!(!world.said().iter().any(|call| call == APPLY));
}
