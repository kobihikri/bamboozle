//! Where a catalogue comes from over the network: a vendor's site read
//! through the catalogue port `bamboozle-preset` declares. Nothing else in the
//! workspace reaches the network.

mod site;

pub use site::SiteCatalogue;
