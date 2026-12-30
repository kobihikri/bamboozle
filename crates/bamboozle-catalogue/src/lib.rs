//! Where a catalogue comes from over the network: a vendor's site read
//! through the catalogue port `bamboozle-preset` declares. Nothing else in the
//! workspace reaches the network.

mod bring;
mod fetch;
mod polymaker;
mod site;
mod site_fetch;
mod whose;

pub use bring::Bring;
pub use fetch::Fetch;
pub use polymaker::Polymaker;
pub use site::SiteCatalogue;
