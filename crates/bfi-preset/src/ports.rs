//! The stages of an import, each a port, and the compositions that hand a
//! preset from one stage to the next.

mod bundle_reader;
mod flattener;
mod identity;
mod installer;
mod journal;
mod profile_library;
mod stages;

pub use bundle_reader::BundleReader;
pub use flattener::Flattener;
pub use identity::Identity;
pub use installer::Installer;
pub use journal::Journal;
pub use profile_library::ProfileLibrary;
pub use stages::Stages;

use crate::Preset;

/// The stage name the journal row of an installed preset carries.
pub const STAGE_INSTALL: &str = "install";

/// Walks every preset of a bundle through the stages in order and answers
/// with the standalone presets that were installed.
pub fn import(stages: &Stages<'_>, bundle: &[u8]) -> Vec<Preset> {
    let (reader, library, flattener, identity, installer, journal) = *stages;
    resolved(reader, library, bundle)
        .iter()
        .map(|pair| {
            let identified = standalone(flattener, identity, pair);
            placed(installer, journal, &identified);
            identified
        })
        .collect()
}

/// Installs one standalone preset and leaves its row in the journal.
pub fn placed(installer: &dyn Installer, journal: &dyn Journal, identified: &Preset) {
    installer.install(identified);
    journal.record(STAGE_INSTALL, identified);
}

/// Every preset a bundle yields, each beside the chain it inherits from.
pub fn resolved(
    reader: &dyn BundleReader,
    library: &dyn ProfileLibrary,
    bundle: &[u8],
) -> Vec<(Preset, Vec<Preset>)> {
    reader
        .read(bundle)
        .into_iter()
        .map(|preset| {
            let chain = library.chain(&preset);
            (preset, chain)
        })
        .collect()
}

/// The standalone preset one resolved pair becomes: flattened against its
/// chain, then identified.
pub fn standalone(
    flattener: &dyn Flattener,
    identity: &dyn Identity,
    pair: &(Preset, Vec<Preset>),
) -> Preset {
    let (preset, chain) = pair;
    let flat = flattener.flatten(preset, chain);
    identity.identify(&flat)
}
