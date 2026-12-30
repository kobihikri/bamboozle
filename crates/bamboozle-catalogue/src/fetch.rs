//! A vendor's package downloaded from the vendor's own site: the file the
//! vendor publishes on its page, asked for only when the page stands on a
//! host the vendor named, and taken within a time limit and a size limit.

use std::time::Duration;

use bamboozle_run::{Acquisition, Answer, Catalogue, Package, Refusal};

use crate::site_fetch::fetched;
use crate::whose::{said, way_on};

/// What parts an address's scheme from its host, and what ends the host.
const SCHEME_ENDS: &str = "://";
const HOST_ENDS: [char; 2] = ['/', ':'];
const NOT_NAMED: &str = "stands on no host the vendor named, so it was not asked for";

/// The fetch of a vendor's package.
/// Contract: docs/contracts/acquisition.md
pub struct Fetch {
    patience: Duration,
    limit: u64,
}

impl Fetch {
    /// A fetch that waits no longer than this and takes no more bytes.
    pub fn within(patience: Duration, limit: u64) -> Self {
        Self { patience, limit }
    }
}

/// The host an address stands on.
fn host(address: &str) -> &str {
    let parted = address.split_once(SCHEME_ENDS);
    let rest = parted.map_or(address, |(_, rest)| rest);
    rest.split(HOST_ENDS).next().unwrap_or_default()
}

impl Acquisition for Fetch {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        let source = [vendor.page(), vendor.package_name()].concat();
        let refused = |why: String| {
            let (reason, way_on) = (format!("{source} {why}"), way_on(vendor));
            Refusal { reason, way_on }
        };
        let named = vendor.hosts().iter().any(|named| named == host(&source));
        let asked = named.then_some((self.patience, self.limit));
        let limits = asked.ok_or_else(|| refused(NOT_NAMED.to_string()))?;
        let bytes = fetched(&source, limits).map_err(refused)?;
        let moved = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        Ok((Package { bytes, source }, moved))
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        said(vendor)
    }
}
