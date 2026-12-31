/// How one change of the plan stands.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stands {
    /// Its turn has not come.
    #[default]
    Waiting,
    /// Its file is being had from the vendor.
    Getting,
    /// It is being written.
    Writing,
    /// It was made.
    Done,
    /// It was refused, or not found afterwards.
    Failed,
    /// The work was stopped before its turn.
    NotTried,
}
