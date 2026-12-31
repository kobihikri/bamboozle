//! The words a state puts in the frame from what the view holds, before
//! the window has its say.

use bamboozle_run::State;

use crate::asking;
use crate::choosing::{changes, question};
use crate::ending::ended;
use crate::reviewing::words;
use crate::view::View;

const HELPER: &str = "Nothing is lost if you stop now.";

/// The states with words of their own in the frame, and what composes them.
const WORDS: &[(State, Words)] = &[
    (State::Asking, asked),
    (State::Applying, helping),
    (State::Choosing, asking),
    (State::Reviewing, words),
    (State::Done, ended),
];

/// Composes one state's own words: its sentence in place of the usual one,
/// what stands at the left of the keys, and whether the state writes.
type Words = fn(&View) -> (Option<String>, String, bool);

/// The words of the view's state, when it has words of its own.
pub(crate) fn words_of(view: &View) -> (Option<String>, String, bool) {
    let own = WORDS.iter().find(|(state, _)| *state == view.state);
    own.map(|(_, words)| words(view)).unwrap_or_default()
}

/// While applying: the helper sentence at the left of the keys.
fn helping(_: &View) -> (Option<String>, String, bool) {
    (None, HELPER.to_string(), false)
}

/// While asking: the question put.
fn asked(view: &View) -> (Option<String>, String, bool) {
    (asking::question(view), String::new(), false)
}

/// While choosing: the question, and what the ticks would change.
fn asking(view: &View) -> (Option<String>, String, bool) {
    (question(view), changes(view), false)
}
