//! The pure half of the importer: a vendor bundle read into presets, a preset
//! flattened against its parent chain, and the standalone custom filament that
//! results. No filesystem and no clock: every input is handed in.
//!
//! The contract this crate fills is `docs/DESIGN.md`; nothing is implemented
//! before the ledger step that proves it.

mod bundle;
mod flatten;
mod identity;
pub mod ports;
mod preset;
mod preset_json;
mod refusal;
mod variants;

pub use bundle::{ZipBundleReader, NOT_A_BUNDLE, NOT_A_FILAMENT, NO_VERSION, VERSION_KEY};
pub use flatten::StudioFlattener;
pub use identity::filament_id;
pub use preset::Preset;
pub use preset_json::{
    json_text, preset_from_json, INCLUDE_KEY, INHERITS_KEY, NAME_KEY, PRESET_EXTENSION,
};
pub use refusal::Refusal;
pub use variants::{NIL, VARIANT_KEY};
