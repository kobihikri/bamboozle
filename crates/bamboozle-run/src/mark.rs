/// The fourteen marks a screen may show, named by what they say.
/// Contract: docs/contracts/clock-and-glyphs.md
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Chosen,
    Open,
    Ticked,
    Unticked,
    Here,
    Failed,
    Added,
    Removed,
    Working,
    Rule,
    Filled,
    Empty,
    Dot,
    /// Ticked for some of what stands below it.
    Partly,
}

impl Mark {
    /// Every mark, in the order the design lists them.
    pub const ALL: [Mark; 14] = [
        Mark::Chosen,
        Mark::Open,
        Mark::Ticked,
        Mark::Unticked,
        Mark::Here,
        Mark::Failed,
        Mark::Added,
        Mark::Removed,
        Mark::Working,
        Mark::Rule,
        Mark::Filled,
        Mark::Empty,
        Mark::Dot,
        Mark::Partly,
    ];
}
