//! The Bambu Studio half of the importer: where Studio keeps its system
//! profiles and user presets, and the one writer that places a custom
//! filament there so Studio keeps it across a launch and a cloud sync.
//!
//! The contract this crate fills is `docs/DESIGN.md`; nothing is implemented
//! before the ledger step that proves it.

mod chosen_printers;
mod collision;
mod data_dir;
mod generics;
mod info;
mod install;
mod library;
mod listed_studio;
mod locate;
mod locator;
mod mac_studio;
mod past;
mod printers;
mod process;
mod record;
mod recorder;
mod removal;
mod standalone;
mod system_tool;
mod writer;
mod writer_dry;

pub use chosen_printers::ChosenPrinters;
pub use data_dir::{
    studio_data_dir, APPDATA_VARIABLE, DATA_FOLDER, HOME_VARIABLE, LINUX, MACOS, WINDOWS,
    XDG_CONFIG_VARIABLE,
};
pub use generics::StudioGenerics;
pub use info::INFO_EXTENSION;
pub use listed_studio::ListedStudio;
pub use locate::CONFIGURATION;
pub use locator::InstalledStudio;
pub use mac_studio::MacStudio;
pub use process::StudioProcess;
pub use recorder::AuditFile;
pub use system_tool::SystemTool;
pub use writer::FolderWriter;
pub use writer_dry::DryRun;
