//! Getting what was ticked: clause SCR-27.

use bamboozle_run::State;
use bamboozle_tui::View;

use crate::{drawn, rows};

const HAD: usize = 3;
const ALL: usize = 7;
/// What the sentence says of the presets that came and those asked for.
const SO_FAR: &str = "3 of 7";
/// A key the choice offers while it hears keys.
const HEARD: &str = "review";

// contract: SCR-27
#[test]
fn what_was_ticked_is_counted_as_it_arrives_and_no_key_is_offered() {
    let asking = View::at(State::Choosing);
    let getting = View {
        getting: Some((HAD, ALL)),
        ..asking.clone()
    };

    let [before, during] = [asking, getting].map(|view| rows(&drawn(&view)).concat());

    let told = |shown: &str| [SO_FAR, HEARD].map(|word| shown.contains(word));
    assert_eq!(told(&before), [false, true], "{before}");
    assert_eq!(told(&during), [true, false], "{during}");
}
