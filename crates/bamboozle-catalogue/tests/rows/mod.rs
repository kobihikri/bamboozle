//! The rows of the vendor suite: one vendor each, with a package shaped like
//! that vendor's own and what the vendor should answer from it.

use bamboozle_catalogue::EverySize;
use bamboozle_run::{Catalogue, Offer, Package, Printer};

pub mod esun;
pub mod open;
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
    vec![
        polymaker::row(),
        open::row(),
        plain(polymaker::row()),
        esun::row(),
    ]
}

/// A vendor's row under the strategy that adds nozzle sizes, where Studio
/// ships no generic preset: everything stays as the vendor has it.
fn plain(row: Row) -> Row {
    let none = Box::new(open::Shipped(Vec::new()));
    Row {
        catalogue: Box::new(EverySize::of(row.catalogue, none)),
        ..row
    }
}

/// How many bytes these are.
pub fn size(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

/// What a vendor should offer a printer: each filament, of one family, at
/// as many of the printer's first nozzle sizes as it is published for.
fn offers(printer: &Printer, family: &str, filaments: &[(&str, usize)]) -> Vec<Offer> {
    let offer = |(material, published): &(&str, usize)| Offer {
        printer: printer.name.clone(),
        material: material.to_string(),
        family: family.to_string(),
        adapted: Vec::new(),
        nozzles: printer.nozzles.iter().take(*published).cloned().collect(),
    };
    filaments.iter().map(offer).collect()
}

/// A row from what it states, a line each: the vendor, a host of its
/// files, the printer set up, its nozzle sizes, the family of its
/// filaments and what its preset files inherit. `filaments` are those the
/// package holds for the printer; `held` is the strategy, its package and
/// the bytes read to answer one preset.
pub fn stating(
    stated: &'static str,
    filaments: &[(&str, usize)],
    held: (Box<dyn Catalogue>, Package, u64),
) -> Row {
    let mut lines = stated.lines();
    let mut next = || lines.next().unwrap_or_default();
    let (vendor, host, name) = (next(), next(), next().to_string());
    let nozzles = next().split_whitespace().map(str::to_string).collect();
    let printer = Printer { name, nozzles };
    let offers = offers(&printer, next(), filaments);
    let (catalogue, package, preset) = held;
    let (named, inherits) = ((vendor, host), next());
    let read = (size(&package.bytes), preset);
    Row {
        catalogue,
        package,
        named,
        printer,
        offers,
        inherits,
        read,
    }
}
