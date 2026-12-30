use crate::event::Event;
use crate::look::look;
use crate::machine::next;
use crate::outcome::Outcome;
use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;
use crate::task::Task;

/// What each state does, answering the event that moves the run on. A state
/// with no entry here ends the run.
const HANDLERS: &[(State, fn(&mut Walk) -> Option<Event>)] =
    &[(State::Starting, begin), (State::Looking, look)];

/// One run in progress: its ports and what it has gathered so far.
pub(crate) struct Walk<'a> {
    pub ports: &'a Ports<'a>,
    /// Every state entered, in order.
    pub visited: Vec<State>,
    /// What failed, by name, with its reason.
    pub failed: Vec<(String, Refusal)>,
}

/// Runs one task through its states with the strategies given, and answers
/// what it left. Contract: docs/contracts/run.md
pub fn run(_task: &Task, ports: &Ports) -> Outcome {
    let mut state = State::Starting;
    let mut walk = Walk {
        ports,
        visited: vec![state],
        failed: Vec::new(),
    };
    while let Some(event) = handle(state, &mut walk) {
        state = next(state, event);
        walk.visited.push(state);
    }
    Outcome {
        ended: state,
        visited: walk.visited,
        held: Vec::new(),
        failed: walk.failed,
        audit: None,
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
