//! The rows of the vendor suite: one vendor each, with a package shaped like
//! that vendor's own and what the vendor should answer from it.

use bamboozle_run::{Catalogue, Offer, Package, Printer};

pub mod polymaker;

/// One vendor under the suite.
pub struct Row {
    /// The vendor's strategy, reading its files from a stand-in.
    pub catalogue: Box<dyn Catalogue>,
    /// A package shaped like the vendor's own.
    pub package: Package,
    /// The vendor's name, and a host its files come from.
    pub named: (&'static str, &'static str),
    /// A printer set up that the vendor serves.
    pub printer: Printer,
    /// What the vendor offers for that printer, in the package's order.
    pub offers: Vec<Offer>,
    /// What the vendor's preset file inherits.
    pub inherits: &'static str,
    /// The bytes read to answer the offers, and to answer one preset.
    pub read: (u64, u64),
}

/// Every vendor the tool knows.
pub fn rows() -> Vec<Row> {
    vec![polymaker::row()]
}
