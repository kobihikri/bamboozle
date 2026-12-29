//! The read stage: a vendor bundle turned into the filament presets it holds.

use crate::{Preset, Refusal};

/// Reads a vendor bundle into its filament presets, in the bundle's order.
pub trait BundleReader {
    fn read(&self, bundle: &[u8]) -> Result<Vec<Preset>, Refusal>;
}
