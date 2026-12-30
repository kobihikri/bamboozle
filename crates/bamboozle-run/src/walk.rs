use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;

/// One run in progress: its ports and what it has gathered so far.
pub(crate) struct Walk<'a> {
    pub ports: &'a Ports<'a>,
    /// Every state entered, in order.
    pub visited: Vec<State>,
    /// What failed, by name, with its reason.
    pub failed: Vec<(String, Refusal)>,
}
