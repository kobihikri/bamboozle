//! A preset's whole ancestry is found among Studio's system profiles: every
//! parent up to the root, and each include template placed so it merges
//! before its owner's own values.

use bfi_preset::ports::ProfileLibrary;
use bfi_preset::{Preset, INCLUDE_KEY, INHERITS_KEY};
use bfi_studio::SystemProfileLibrary;
use std::path::Path;

const SYSTEM_PROFILES: &str = "../../fixtures/studio-system";
/// A vendor preset shaped as the golden one is: one parent, one include.
const VENDOR_PRESET: &str = "Vendor PLA @Bambu Lab H2C 0.4 nozzle";
/// The template the nearest parent includes.
const PARENT_TEMPLATE: &str = "fdm_filament_template_direct_dual_e3d";
/// The vendor preset's ancestry, nearest first: its own include, its parent,
/// that parent's include, then each parent up to the root.
const ANCESTRY: [&str; 6] = [
    "fdm_filament_template_direct_dual",
    "Generic PLA @BBL H2C 0.4 nozzle",
    PARENT_TEMPLATE,
    "Generic PLA @base",
    "fdm_filament_pla",
    "fdm_filament_common",
];

/// The vendor preset's nearest parent, and the names the library answers for it.
fn resolved() -> (&'static str, Vec<String>) {
    let [own_template, parent, ..] = ANCESTRY;
    let includes = vec![own_template.to_string()];
    let named = Preset::named(VENDOR_PRESET);
    let preset = named
        .with_text(INHERITS_KEY, parent)
        .with(INCLUDE_KEY, includes);
    let system_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(SYSTEM_PROFILES);
    let chain = SystemProfileLibrary::open(&system_dir).chain(&preset);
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
