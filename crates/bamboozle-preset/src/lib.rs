//! The pure half of the importer: a vendor bundle read into presets, a preset
//! flattened against its parent chain, and the standalone custom filament that
//! results. No filesystem and no clock: every input is handed in.
//!
//! The contract this crate fills is `docs/DESIGN.md`; nothing is implemented
//! before the ledger step that proves it.

mod bundle;
mod bundle_packed;
mod catalogue_choice;
mod catalogue_folder;
mod catalogue_offer;
mod catalogue_source;
mod flatten;
mod identity;
mod ports;
mod preset;
mod preset_json;
mod preset_json_records;
mod preset_json_write;
mod refusal;
mod variants;

pub use bundle::{unpacked, NOT_A_BUNDLE, SETTINGS_ID_KEY, VERSION_KEY};
pub use bundle_packed::packed;
pub use catalogue_choice::chosen_for;
pub use catalogue_folder::{FolderCatalogue, INDEX_FILE};
pub use catalogue_offer::{offers, Offer};
pub use catalogue_source::CatalogueSource;
pub use flatten::StudioFlattener;
pub use identity::{
    filament_id, standalone_presets, BASE_ID_KEY, FROM_KEY, ID_KEY, PRINTERS_KEY, SETTING_ID_KEY,
    USER_ORIGIN,
};
pub use ports::Flattener;
pub use preset::Preset;
pub use preset_json::{
    json_text, json_text_within, preset_from_json, INCLUDE_KEY, INHERITS_KEY, NAME_KEY,
    PRESET_EXTENSION,
};
pub use preset_json_records::{nested_texts, records, Record};
pub use preset_json_write::{json_row, preset_to_json};
pub use refusal::Refusal;
pub use variants::{NIL, VARIANT_KEY};
