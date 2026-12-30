/// Where a run stands, as the state table of the design names it.
/// Contract: docs/contracts/run.md
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Starting,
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
    pub const ALL: [State; 11] = [
        State::Starting,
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

    /// Whether nothing moves a run on from here.
    pub fn is_final(self) -> bool {
        matches!(self, State::Done | State::Left)
    }
}
