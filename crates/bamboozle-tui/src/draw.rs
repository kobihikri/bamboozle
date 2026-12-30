use ratatui::Frame;

use bamboozle_run::State;
use ratatui::layout::Rect;

use crate::chrome::chrome;
use crate::looking::looking;
use crate::view::View;

/// What a state draws below its sentence. A state with no entry draws
/// nothing there.
const BODIES: &[(State, Body)] = &[(State::Starting, looking), (State::Looking, looking)];

/// Draws one state's own part into the body of the frame.
type Body = fn(&View, Rect, &mut Frame);

/// Draws one state of the run onto a frame of any size, whole, reading the
/// size from the frame. Contract: docs/contracts/screen.md
pub fn draw(view: &View, frame: &mut Frame) {
    let body = chrome(view.state, frame);
    let own = BODIES.iter().find(|(state, _)| *state == view.state);
    if let Some((_, own)) = own {
        own(view, body, frame);
    }
}
