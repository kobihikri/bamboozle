//! A preset's whole ancestry is found among Studio's system profiles: every
//! parent up to the root, and each include template placed so it merges
//! before its owner's own values.

use bamboozle_preset::ports::ProfileLibrary;
use bamboozle_preset::{Preset, INCLUDE_KEY, INHERITS_KEY};
use bamboozle_studio::SystemProfileLibrary;

mod support;

/// A vendor preset shaped as the golden one is: one parent, one include.
const VENDOR_PRESET: &str = "Vendor PLA @Bambu Lab H2C 0.4 nozzle";
/// The template the nearest parent includes.
const PARENT_TEMPLATE: &str = "fdm_filament_template_direct_dual_e3d";
/// The vendor preset's ancestry, nearest first: its parent, that parent's
/// include, then each parent up to the root. Its own include is not among
/// them: Studio follows includes for system profiles only.
const ANCESTRY: [&str; 5] = [
    "Generic PLA @BBL H2C 0.4 nozzle",
    PARENT_TEMPLATE,
    "Generic PLA @base",
    "fdm_filament_pla",
    "fdm_filament_common",
];

/// The vendor preset's nearest parent, and the names the library answers for it.
fn resolved() -> (&'static str, Vec<String>) {
    let [parent, ..] = ANCESTRY;
    let includes = vec!["fdm_filament_template_direct_dual".to_string()];
    let named = Preset::named(VENDOR_PRESET);
    let preset = named
        .with_text(INHERITS_KEY, parent)
        .with(INCLUDE_KEY, includes);
    let library = SystemProfileLibrary::open(&support::system_dir());
    let chain = library.chain(&preset).unwrap_or_default();
    let names = chain.iter().map(|ancestor| ancestor.name().to_string());
    (parent, names.collect())
}

#[test]
fn library_chain_reaches_the_root() {
    let (_, names) = resolved();

    assert_eq!(
        names, ANCESTRY,
        "every ancestor is listed, nearest first, down to the root"
    );
}

#[test]
fn library_chain_places_includes_first() {
    let (parent, names) = resolved();

    let owner_then_template = [parent, PARENT_TEMPLATE];
    let mut neighbours = names.windows(owner_then_template.len());
    assert!(
        neighbours.any(|pair| pair == owner_then_template),
        "an include template stands right behind its owner, so it merges just before the owner's own values: {names:?}"
    );
}
