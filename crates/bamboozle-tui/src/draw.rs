use ratatui::Frame;

use bamboozle_run::State;
use ratatui::layout::Rect;

use crate::applying::applying;
use crate::choosing::{changes, choosing, question};
use crate::chrome::chrome;
use crate::ending::ending;
use crate::looking::looking;
use crate::reviewing::{reviewing, waiting, words};
use crate::small::{ask, tightness, too_small, NO_CHANGES, NO_HELPER};
use crate::view::View;

/// What a state draws below its sentence. A state with no entry draws
/// nothing there.
const BODIES: &[(State, Body)] = &[
    (State::Starting, looking),
    (State::Looking, looking),
    (State::Choosing, choosing),
    (State::Reviewing, reviewing),
    (State::WaitingForStudio, waiting),
    (State::Applying, applying),
    (State::Verifying, applying),
    (State::Done, ending),
    (State::PartlyDone, ending),
    (State::Failed, ending),
    (State::Left, ending),
];

/// The states whose words at the left of the keys go as the window narrows,
/// each with how tight the window is when they do.
const LEFT_GOES: &[(State, u16)] = &[
    (State::Applying, NO_HELPER),
    (State::Choosing, NO_CHANGES),
    (State::Reviewing, NO_CHANGES),
];

const HELPER: &str = "Nothing is lost if you stop now.";

/// Draws one state's own part into the body of the frame.
type Body = fn(&View, Rect, &mut Frame);

/// Draws one state of the run onto a frame of any size, whole, reading the
/// size from the frame. Contract: docs/contracts/screen.md
pub fn draw(view: &View, frame: &mut Frame) {
    if too_small(frame) {
        return ask(frame);
    }
    let tight = tightness(frame.area().width);
    let body = chrome(view.state, says(view, tight), frame);
    let own = BODIES.iter().find(|(state, _)| *state == view.state);
    if let Some((_, own)) = own {
        own(view, body, frame);
    }
}

/// The words a state puts in the frame from what the view holds: its
/// question in place of the usual one, and what will change.
fn says(view: &View, tight: u16) -> (Option<String>, String, bool) {
    let (asked, left, writes) = words_of(view);
    let goes = LEFT_GOES.iter().find(|(state, _)| *state == view.state);
    let kept = goes.is_none_or(|(_, at)| tight < *at);
    let left = [left].into_iter().filter(|_| kept).collect();
    (asked, left, writes)
}

/// The same words, before the window has its say.
fn words_of(view: &View) -> (Option<String>, String, bool) {
    if view.state == State::Applying {
        return (None, HELPER.to_string(), false);
    }
    if view.state == State::Choosing {
        return (question(view), changes(view), false);
    }
    if view.state == State::Reviewing {
        return words(view);
    }
    Default::default()
}
