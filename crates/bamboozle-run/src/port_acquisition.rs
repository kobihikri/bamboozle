use std::path::PathBuf;
use std::time::SystemTime;

use crate::answer::Answer;
use crate::package::Package;
use crate::port_catalogue::Catalogue;

/// How a vendor's files arrive: the tool fetches them from the manufacturer's
/// site, or the person downloaded them and the tool finds them.
/// Contract: docs/contracts/acquisition.md
pub trait Acquisition {
    /// The vendor's package, with where it came from.
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package>;
    /// The hosts that getting the vendor's package contacts: the vendor's
    /// own, unless the strategy contacts none.
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        vendor.hosts()
    }
    /// The folder a file the person brings is looked for in; none when the
    /// strategy looks for none.
    fn folder(&self, _: &dyn Catalogue) -> Option<PathBuf> {
        None
    }
    /// When the vendor's package was retrieved; none when it is of this
    /// moment, or there is none.
    fn retrieved(&self, _: &dyn Catalogue) -> Option<SystemTime> {
        None
    }
    /// The one sentence saying the files come from the manufacturer's own
    /// site and belong to the manufacturer.
    fn whose(&self, vendor: &dyn Catalogue) -> String;
}
