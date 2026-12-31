//! A vendor's site as a source of a catalogue: the index and each preset
//! fetched by address, one request a file.
//!
//! Every fetch carries a total time limit and a size limit, because a site
//! nobody here runs may never answer or may answer without end. A path comes
//! from the vendor's index, so it is encoded byte by byte before it is asked
//! for. Linear in the bytes of the path and of the file.

use bamboozle_preset::{CatalogueSource, Refusal, INDEX_FILE};
use std::cell::OnceCell;
use std::time::Duration;
use ureq::Agent;

/// The largest file taken unless a catalogue is told otherwise.
const USUAL_LIMIT: u64 = 4 * 1024 * 1024;
/// How long one file is waited for unless a catalogue is told otherwise.
const USUAL_PATIENCE: Duration = Duration::from_secs(30);
/// What an address reached over TLS begins with.
pub(crate) const SECURE: &str = "https://";
/// What stands between the parts of an address.
const BETWEEN: char = '/';
/// The bytes of a path that are sent as they are.
const PLAIN: &[u8] = b"-._~/";
/// What a file the site did not give is refused as.
const NOT_FETCHED: &str = "was not fetched from the catalogue's site";

/// The catalogue one site serves.
/// Contract: docs/contracts/vendor-source.md
pub struct SiteCatalogue {
    base: String,
    limit: u64,
    patience: Duration,
    /// The one client of every fetch: it keeps a connection the site leaves
    /// open, so the next file does not wait for a new one.
    client: OnceCell<Agent>,
}

impl SiteCatalogue {
    /// The catalogue served under this address, with the usual limits.
    pub fn at(base: &str) -> Self {
        Self {
            base: base.trim_end_matches(BETWEEN).to_string(),
            limit: USUAL_LIMIT,
            patience: USUAL_PATIENCE,
            client: OnceCell::new(),
        }
    }

    /// The same catalogue taking no file larger than this many bytes.
    pub fn limited_to(self, limit: u64) -> Self {
        Self { limit, ..self }
    }

    /// The same catalogue waiting no longer than this for one file.
    pub fn within(self, patience: Duration) -> Self {
        Self { patience, ..self }
    }

    /// A client that gives up after this catalogue's patience, and that
    /// stays on TLS when the catalogue's own address is reached over it.
    fn agent(&self) -> Agent {
        let config = Agent::config_builder()
            .timeout_global(Some(self.patience))
            .https_only(self.base.starts_with(SECURE))
            .build();
        config.into()
    }

    /// One file of the site, within the limits, or why it was not taken.
    fn fetched(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let address = format!("{}{BETWEEN}{}", self.base, encoded(path));
        let client = self.client.get_or_init(|| self.agent());
        let answered = client.get(&address).call();
        let read = answered.and_then(|mut response| {
            let body = response.body_mut().with_config().limit(self.limit);
            body.read_to_vec()
        });
        read.map_err(|error| Refusal::of(path, &format!("{NOT_FETCHED}: {error}")))
    }
}

/// A path as an address carries it: every byte but letters, digits, the
/// unreserved marks and the slash written as a percent and two hex digits.
fn encoded(path: &str) -> String {
    path.bytes().map(escaped).collect()
}

/// One byte of a path as an address carries it.
fn escaped(byte: u8) -> String {
    let plain = byte.is_ascii_alphanumeric() || PLAIN.contains(&byte);
    let as_is = plain.then(|| char::from(byte).to_string());
    as_is.unwrap_or_else(|| format!("%{byte:02X}"))
}

impl CatalogueSource for SiteCatalogue {
    fn index(&self) -> Result<Vec<u8>, Refusal> {
        self.fetched(INDEX_FILE)
    }

    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        self.fetched(path)
    }
}
