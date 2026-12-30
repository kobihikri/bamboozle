use crate::event::Event;
use crate::machine::next;
use crate::outcome::Outcome;
use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;
use crate::task::Task;

const TASK: &str = "the run";
const UNWRITTEN: &str = "the run is declared and not yet written";

/// Runs one task through its states with the strategies given, and answers
/// what it left. Contract: docs/contracts/run.md
pub fn run(_task: &Task, ports: &Ports) -> Outcome {
    let looking = next(State::Starting, Event::Began);
    let refusal = match ports.locator.find() {
        Err(refusal) => refusal,
        Ok(_) => unwritten(),
    };
    let ended = next(looking, Event::Refused);
    Outcome {
        ended,
        visited: vec![State::Starting, looking, ended],
        held: Vec::new(),
        failed: vec![(TASK.to_string(), refusal)],
        audit: None,
    }
}

/// The refusal of everything past looking for Studio, until it is written.
fn unwritten() -> Refusal {
    Refusal {
        reason: UNWRITTEN.to_string(),
        way_on: None,
    }
}
