use crate::row::Row;

/// The filaments of one material family, under one heading.
/// Contract: docs/contracts/screen.md
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Family {
    /// The family's name, such as PLA.
    pub name: String,
    /// Whether the person opened it.
    pub open: bool,
    /// Its filaments, in the order the vendor lists them.
    pub rows: Vec<Row>,
}
