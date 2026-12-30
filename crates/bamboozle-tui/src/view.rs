use bamboozle_run::State;

/// Everything one frame is drawn from: the run as it stands at this moment.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The state the run is in.
    pub state: State,
}
