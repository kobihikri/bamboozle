/// What a person asked one run to do.
/// Contract: docs/contracts/run.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Task {
    /// The vendors to offer, by name; none means every vendor composed in.
    pub vendors: Vec<String>,
    /// Whether nothing is to be written.
    pub dry_run: bool,
}
