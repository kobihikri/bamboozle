use crate::call::{call, Asked};
use crate::event::Event;
use crate::walk::Walk;

/// Waiting for Studio: asks the person to have Bambu Studio closed and
/// looks again each time they say to; the run goes on only once Studio is
/// seen closed, and leaves when the person does.
pub(crate) fn wait(walk: &mut Walk) -> Option<Event> {
    while walk.ports.face.close_studio() {
        if closed(walk) {
            return Some(Event::StudioClosed);
        }
    }
    Some(Event::Quit)
}

/// Whether Studio is seen closed; an answer that cannot be read counts as
/// running, so nothing is written on a guess.
pub(crate) fn closed(walk: &Walk) -> bool {
    let asked = || walk.ports.locator.is_running();
    let runs = call(walk.ports, Asked::IsRunning, asked);
    matches!(runs, Ok(false))
}
