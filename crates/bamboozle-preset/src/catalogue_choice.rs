//! The choice a user makes in the catalogue, applied to a vendor's stored
//! preset: such a preset is for every printer it lists, and what is installed
//! is for the printers chosen among them.
//!
//! Each of the preset's printers is looked up among those chosen, a handful.

use crate::identity::PRINTERS_KEY;
use crate::Preset;

/// A stored preset as it is installed for a choice of printers: every setting
/// as stored, and for those of its own printers that were chosen, in its own
/// order. A printer it is not for is never added.
/// Contract: docs/contracts/preset-files.md
pub fn chosen_for(stored: &Preset, chosen: &[String]) -> Preset {
    let own = stored.value(PRINTERS_KEY).unwrap_or_default().iter();
    let kept = own.filter(|printer| chosen.contains(printer));
    stored.clone().with(PRINTERS_KEY, kept.cloned().collect())
}
