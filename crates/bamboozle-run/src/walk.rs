use crate::offer::Offer;
use crate::ports::Ports;
use crate::refusal::Refusal;
use crate::state::State;
use crate::tick::Tick;

/// One run in progress: its ports and what it has gathered so far.
pub(crate) struct Walk<'a> {
    pub ports: &'a Ports<'a>,
    /// Every state entered, in order.
    pub visited: Vec<State>,
    /// What failed, by name, with its reason.
    pub failed: Vec<(String, Refusal)>,
    /// What the vendors offer for the printers found.
    pub offers: Vec<Offer>,
    /// The presets this tool installed before the run.
    pub installed: Vec<String>,
    /// What the person ticked.
    pub ticks: Vec<Tick>,
}

impl<'a> Walk<'a> {
    /// A run that has not yet left its first state.
    pub fn starting(ports: &'a Ports<'a>) -> Walk<'a> {
        Walk {
            ports,
            visited: vec![State::Starting],
            failed: Vec::new(),
            offers: Vec::new(),
            installed: Vec::new(),
            ticks: Vec::new(),
        }
    }
}
