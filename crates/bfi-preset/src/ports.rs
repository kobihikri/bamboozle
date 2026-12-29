//! The stages of an import, each a port, and the compositions that hand a
//! preset from one stage to the next. Every preset of a bundle is read and
//! resolved before any is installed, so a refusal leaves nothing written.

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

use crate::{Preset, Refusal};

/// The stage name the journal row of an installed preset carries.
pub const STAGE_INSTALL: &str = "install";

/// Walks every preset of a bundle through the stages in order and answers
/// with the standalone presets that were installed, or the first refusal.
pub fn import(stages: &Stages<'_>, bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
    let (reader, library, flattener, identity, installer, journal) = *stages;
    let pairs = resolved(reader, library, bundle)?;
    let identified = pairs
        .iter()
        .flat_map(|pair| standalone(flattener, identity, pair));
    let identified: Vec<Preset> = identified.collect();
    identified
        .iter()
        .try_for_each(|preset| placed(installer, journal, preset))?;
    Ok(identified)
}

/// Installs one standalone preset and leaves its row in the journal.
pub fn placed(
    installer: &dyn Installer,
    journal: &dyn Journal,
    identified: &Preset,
) -> Result<(), Refusal> {
    installer.install(identified)?;
    journal.record(STAGE_INSTALL, identified);
    Ok(())
}

/// Every preset a bundle yields, each beside the chain it inherits from.
pub fn resolved(
    reader: &dyn BundleReader,
    library: &dyn ProfileLibrary,
    bundle: &[u8],
) -> Result<Vec<(Preset, Vec<Preset>)>, Refusal> {
    let presets = reader.read(bundle)?;
    let paired = presets
        .into_iter()
        .map(|preset| library.chain(&preset).map(|chain| (preset, chain)));
    paired.collect()
}

/// The standalone presets one resolved pair becomes: flattened against its
/// chain, then identified once for each printer it is for.
pub fn standalone(
    flattener: &dyn Flattener,
    identity: &dyn Identity,
    pair: &(Preset, Vec<Preset>),
) -> Vec<Preset> {
    let (preset, chain) = pair;
    let flat = flattener.flatten(preset, chain);
    identity.identify(&flat)
}
