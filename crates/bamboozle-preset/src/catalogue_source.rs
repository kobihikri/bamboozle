//! The port a catalogue is read through: a vendor's index of presets, and
//! each preset at the path the index names. A vendor's site, a folder laid
//! out like one, and any later vendor are sources behind it; the catalogue
//! itself names none of them.

use crate::Refusal;

/// Where a catalogue's index and presets come from.
/// Contract: docs/contracts/vendor-source.md
pub trait CatalogueSource {
    /// The vendor's index, as the bytes it is published as.
    fn index(&self) -> Result<Vec<u8>, Refusal>;

    /// One preset, at the path the index names it under.
    fn preset(&self, path: &str) -> Result<Vec<u8>, Refusal>;
}
