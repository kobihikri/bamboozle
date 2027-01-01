//! Where a catalogue comes from over the network: a vendor's site read
//! through the catalogue port `bamboozle-preset` declares. Nothing else in the
//! workspace reaches the network.

mod awaited;
mod bring;
mod carried;
mod carry;
mod esun;
mod esun_package;
mod fetch;
mod keep;
mod open_esun;
mod open_package;
mod opened;
mod polymaker;
mod preset_form;
mod site;
mod site_fetch;
mod whose;

pub use awaited::Awaited;
pub use bring::Bring;
pub use carried::CarriedCatalogue;
pub use carry::Carry;
pub use esun::Esun;
pub use fetch::Fetch;
pub use keep::Keep;
pub use open_esun::OpenEsun;
pub use polymaker::Polymaker;
pub use site::SiteCatalogue;
