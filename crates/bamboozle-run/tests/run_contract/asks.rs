//! What the run asks before it looks: clauses RUN-22 and RUN-23.

use bamboozle_run::{Brought, Catalogue, Maker, State, Task};

use crate::states::SECOND;
use crate::support::script::{Script, FIND, FOLDER};
use crate::support::script_face::{ANNOUNCE, ASK};
use crate::support::script_vendor::{HOST, PACKAGE, PACKAGE_NAME, VENDOR};

const BESIDE: usize = 2;
const ONE: usize = 1;
const TWICE: usize = 2;

/// The states of a run whose person goes back from choosing and then leaves.
const BACK_TO_ASKING: [State; 6] = [
    State::Starting,
    State::Asking,
    State::Looking,
    State::Choosing,
    State::Asking,
    State::Left,
];

/// How often the run made this call.
fn times(world: &Script, call: &str) -> usize {
    world.said().iter().filter(|made| *made == call).count()
}

// contract: RUN-22
#[test]
fn the_run_asks_first_and_looks_for_the_vendors_answered_alone() {
    let world = Script {
        beside: BESIDE,
        ..Script::default()
    };
    world.asks.replace([Some(vec![SECOND])].into());

    world.run(&Task::default());

    let said = world.said();
    let place = |call: &str| said.iter().position(|made| made == call);
    let looked = (times(&world, ANNOUNCE), times(&world, PACKAGE));
    assert_eq!(world.makers.borrow().len(), BESIDE + ONE);
    assert!(place(ASK).is_some() && place(ASK) < place(FIND));
    assert_eq!(looked, (ONE, ONE), "{said:?}");
}

// contract: RUN-22
#[test]
fn a_run_that_is_told_nothing_to_do_asks_first_and_ends_there() {
    let world = Script::default();
    world.asks.replace([None].into());

    let outcome = world.run(&Task::default());

    assert_eq!(outcome.ended, State::Left);
    assert_eq!(world.said(), [ASK]);
}

// contract: RUN-23
#[test]
fn going_back_from_choosing_asks_again_and_looks_for_what_is_then_answered() {
    let world = Script::default();
    world.backs.replace([true].into());
    world.asks.replace([Some(vec![usize::MIN]), None].into());

    let outcome = world.run(&Task::default());

    assert_eq!(outcome.visited, BACK_TO_ASKING);
    assert_eq!(times(&world, ASK), TWICE);
}

// contract: RUN-25
#[test]
fn a_vendor_asked_about_comes_with_the_file_the_person_brings() {
    let world = Script::default();
    let [file, page, folder] = [PACKAGE_NAME, HOST, FOLDER].map(str::to_string);
    let brought = Some(Brought { file, page, folder });
    let name = VENDOR.to_string();

    world.run(&Task::default());

    assert_eq!(*world.makers.borrow(), [Maker { name, brought }]);
}

// contract: CAT-13
#[test]
fn a_vendor_publishes_its_own_files_unless_it_says_otherwise() {
    assert_eq!(Script::default().publisher(), VENDOR);
}
