/// The terms a vendor publishes its files under.
/// Contract: docs/contracts/catalogue.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Licence {
    /// The licence's name, or the plain statement of the vendor's terms.
    pub name: String,
    /// The address where the vendor states it.
    pub stated_at: String,
}
