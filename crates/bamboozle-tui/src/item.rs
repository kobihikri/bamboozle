use bamboozle_run::Mark;

/// One row of a page's list.
/// Contract: docs/contracts/pages.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    /// What the row is.
    pub name: String,
    /// A word or a count at the row's right edge.
    pub note: String,
    /// The mark before the name, when the row has a state.
    pub mark: Option<Mark>,
    /// Whether it heads the rows below it, and is no place to stand.
    pub heading: bool,
}
