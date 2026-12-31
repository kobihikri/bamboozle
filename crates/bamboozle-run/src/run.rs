use crate::apply::apply;
use crate::ask::ask;
use crate::choose::choose;
use crate::event::Event;
use crate::look::look;
use crate::machine::next;
use crate::outcome::Outcome;
use crate::ports::Ports;
use crate::retry::retry;
use crate::review::review;
use crate::state::State;
use crate::task::Task;
use crate::verify::verify;
use crate::wait::wait;
use crate::walk::Walk;

/// What each state does, answering the event that moves the run on. A state
/// with no entry here ends the run.
const HANDLERS: &[(State, Handler)] = &[
    (State::Starting, begin),
    (State::Asking, ask),
    (State::Looking, look),
    (State::Choosing, choose),
    (State::Reviewing, review),
    (State::WaitingForStudio, wait),
    (State::Applying, apply),
    (State::Verifying, verify),
    (State::Failed, retry),
    (State::PartlyDone, retry),
];

/// What one state does to the walk, answering the event that moves it on.
type Handler = fn(&mut Walk) -> Option<Event>;

/// Runs one task through its states with the strategies given, and answers
/// what it left. Contract: docs/contracts/run.md
pub fn run(_task: &Task, ports: &Ports) -> Outcome {
    let mut state = State::Starting;
    let mut walk = Walk::starting(ports);
    while let Some(event) = handle(state, &mut walk) {
        state = next(state, event);
        walk.visited.push(state);
    }
    Outcome {
        ended: state,
        visited: walk.visited,
        held: walk.held,
        plan: walk.plan,
        fates: walk.fates,
        failed: walk.failed,
        audit: Some(ports.recorder.path()),
    }
}

/// Does what the state asks, when the table gives it something to do.
fn handle(state: State, walk: &mut Walk) -> Option<Event> {
    let (_, handler) = HANDLERS.iter().find(|(at, _)| *at == state)?;
    handler(walk)
}

fn begin(_walk: &mut Walk) -> Option<Event> {
    Some(Event::Began)
}
