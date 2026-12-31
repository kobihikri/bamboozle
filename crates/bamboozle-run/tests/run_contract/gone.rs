//! Removing what is installed by its name alone: clause RUN-26.

use bamboozle_run::{Change, Task};

use crate::support::script::Script;
use crate::support::script_face::ANNOUNCE;
use crate::support::script_vendor::PACKAGE;

const KEPT: &str = "Gone Suite Kept";
const NAMED: &str = "Gone Suite Named";
const NEVER_THERE: &str = "Gone Suite Never There";

// contract: RUN-26
#[test]
fn what_is_named_is_removed_without_a_vendor() {
    let world = Script {
        installed: [KEPT, NAMED].map(String::from).to_vec(),
        ..Script::default()
    };
    world.asks.replace([Some(Vec::new())].into());
    let named = [NAMED, NEVER_THERE].map(String::from).to_vec();
    world.gone.replace([named].into());

    let outcome = world.run(&Task::default());

    let said = world.said();
    assert_eq!(outcome.plan.changes, [Change::Remove(NAMED.to_string())]);
    assert!(said.iter().all(|call| call != ANNOUNCE && call != PACKAGE));
}
