//! Finding a filament by typing on the guided screen: clause FACE-14.

use std::cell::RefCell;
use std::collections::VecDeque;

use bamboozle_cli::Guided;
use bamboozle_run::{Chosen, Face};
use bamboozle_tui::View;

use crate::{offers, ticked, FIRST, LEAVE, SECOND};

/// The keys of a person who starts to find, types a letter that is also a
/// key elsewhere and matches nothing, ends the typing, tries to tick, and
/// brings every filament back; who types another letter and gives that up
/// while typing; and who then finds the second filament by two letters
/// with one mistyped and erased, ends the typing, ticks what is left,
/// brings every filament back and goes on.
const FINDING: &str = "/ q enter space esc / z esc / g x backspace l enter space esc enter";
/// What was typed at each of three moments.
const A_KEY_ELSEWHERE: &str = "q";
const GIVEN_UP: &str = "z";
const TWO_LETTERS: &str = "gl";

// contract: FACE-14
#[test]
fn typing_after_the_find_key_keeps_matching_filaments_until_esc() {
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(FINDING.split_whitespace().collect::<VecDeque<_>>());
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();

    let chosen = Guided::new(&show, &key).choose(&offers(), &[]);

    let views = views.borrow();
    let finds: Vec<Option<&str>> = views.iter().map(|view| view.find.as_deref()).collect();
    let last = |text: &str| finds.iter().rposition(|find| *find == Some(text));
    let found = last(TWO_LETTERS).map(|place| views[place].cursor);
    let given_up = last(GIVEN_UP).and_then(|place| finds.get(place + SECOND));
    assert_eq!(chosen, Chosen::Ticks(vec![ticked(SECOND)]), "the one found");
    assert!(last(A_KEY_ELSEWHERE).is_some(), "a letter, typed");
    assert_eq!(given_up, Some(&None), "esc while typing");
    assert_eq!(found, Some((FIRST, SECOND)), "the cursor is on the match");
    assert_eq!(finds.last(), Some(&None), "every filament is back");
}
