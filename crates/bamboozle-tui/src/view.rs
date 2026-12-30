use bamboozle_run::State;

use crate::call::Call;

/// Everything one frame is drawn from: the run as it stands at this moment.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The state the run is in.
    pub state: State,
    /// The hosts the run will contact.
    pub hosts: Vec<String>,
    /// The sentence saying whose files those hosts hold.
    pub whose: String,
    /// The calls made so far, oldest first.
    pub calls: Vec<Call>,
}

impl View {
    /// A view of a run that has just entered this state, with nothing yet
    /// gathered.
    pub fn at(state: State) -> View {
        View {
            state,
            hosts: Vec::new(),
            whose: String::new(),
            calls: Vec::new(),
        }
    }
}
