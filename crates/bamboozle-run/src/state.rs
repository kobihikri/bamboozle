/// Where a run stands, as the state table of the design names it.
/// Contract: docs/contracts/run.md
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Starting,
    Asking,
    Looking,
    Choosing,
    Reviewing,
    WaitingForStudio,
    Applying,
    Verifying,
    Done,
    PartlyDone,
    Failed,
    Left,
}

impl State {
    /// Every state, for a test or a table to walk.
    pub const ALL: [State; 12] = [
        State::Starting,
        State::Asking,
        State::Looking,
        State::Choosing,
        State::Reviewing,
        State::WaitingForStudio,
        State::Applying,
        State::Verifying,
        State::Done,
        State::PartlyDone,
        State::Failed,
        State::Left,
    ];
}
