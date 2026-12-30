use std::path::PathBuf;

use crate::fate::Fate;
use crate::plan::Plan;
use crate::refusal::Refusal;
use crate::state::State;

/// What a run leaves behind when it ends.
/// Contract: docs/contracts/run.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The state the run ended in.
    pub ended: State,
    /// Every state the run was in, in the order it entered them.
    pub visited: Vec<State>,
    /// The names of the changes that were applied and verified.
    pub held: Vec<String>,
    /// The changes that failed, each by name with its reason.
    pub failed: Vec<(String, Refusal)>,
    /// Everything the run meant to do, as the person last reviewed it.
    pub plan: Plan,
    /// What became of each change of the plan, in the plan's order.
    pub fates: Vec<Fate>,
    /// The audit file's full path, when a recorder kept one.
    pub audit: Option<PathBuf>,
}
