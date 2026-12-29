//! The Bambu Studio half of the importer: where Studio keeps its system
//! profiles and user presets, and the one writer that places a custom
//! filament there so Studio keeps it across a launch and a cloud sync.
//!
//! The contract this crate fills is `docs/DESIGN.md`; nothing is implemented
//! before the ledger step that proves it.

mod library;

pub use library::SystemProfileLibrary;
