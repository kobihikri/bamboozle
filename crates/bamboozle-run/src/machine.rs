use crate::event::Event;
use crate::state::State;

/// Every move a run may make: from a state, by an event, to a state.
const MOVES: [(State, Event, State); 15] = [
    (State::Starting, Event::Began, State::Looking),
    (State::Looking, Event::Found, State::Choosing),
    (State::Looking, Event::Refused, State::Failed),
    (State::Failed, Event::Retried, State::Looking),
    (State::Choosing, Event::Continued, State::Reviewing),
    (State::Reviewing, Event::WentBack, State::Choosing),
    (State::Reviewing, Event::Approved, State::Applying),
    (
        State::Reviewing,
        Event::ApprovedWhileOpen,
        State::WaitingForStudio,
    ),
    (State::WaitingForStudio, Event::WentBack, State::Reviewing),
    (
        State::WaitingForStudio,
        Event::StudioClosed,
        State::Applying,
    ),
    (State::Applying, Event::AllTried, State::Verifying),
    (State::Applying, Event::Stopped, State::Verifying),
    (State::Verifying, Event::AllHeld, State::Done),
    (State::Verifying, Event::SomeFailed, State::PartlyDone),
    (State::PartlyDone, Event::Retried, State::Applying),
];

/// Where a run stands after `event` happens to it in `state`.
///
/// An event the state does not offer moves nothing.
pub fn next(state: State, event: Event) -> State {
    if event == Event::Quit {
        return left(state);
    }
    MOVES
        .iter()
        .find(|(from, by, _)| (*from, *by) == (state, event))
        .map_or(state, |(_, _, to)| *to)
}

/// Quitting leaves a run, except while it writes or once it has ended.
fn left(state: State) -> State {
    if state == State::Applying || state.is_final() {
        state
    } else {
        State::Left
    }
}
