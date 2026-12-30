/// A vendor's package of files, as it arrived.
/// Contract: docs/contracts/acquisition.md
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The package's bytes, unopened.
    pub bytes: Vec<u8>,
    /// Where it came from: the address fetched, or the file found.
    pub source: String,
}
