use crate::outcome::Outcome;
use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;
use crate::task::Task;

const TASK: &str = "the run";
const UNWRITTEN: &str = "the run is declared and not yet written";

/// Runs one task through its states with the strategies given, and answers
/// what it left. Contract: docs/contracts/run.md
pub fn run(_task: &Task, _ports: &Ports) -> Outcome {
    let refusal = Refusal {
        reason: UNWRITTEN.to_string(),
        way_on: None,
    };
    Outcome {
        ended: State::Failed,
        held: Vec::new(),
        failed: vec![(TASK.to_string(), refusal)],
        audit: None,
    }
}
