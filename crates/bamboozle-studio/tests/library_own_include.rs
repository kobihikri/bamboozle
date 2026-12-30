//! A preset being imported is resolved through its parent alone: the include
//! templates it names itself are not laid over that parent, as Studio's own
//! resolution of the golden preset shows. A system profile's includes still are.

use bamboozle_preset::{Preset, INCLUDE_KEY, INHERITS_KEY};
use bamboozle_studio::SystemProfileLibrary;

mod support;

const CHILD: &str = "A vendor preset naming a template of its own";
const PARENT: &str = "Generic PLA @BBL H2C 0.4 nozzle";
const OWN_TEMPLATE: &str = "fdm_filament_template_direct_dual";
const PARENT_TEMPLATE: &str = "fdm_filament_template_direct_dual_e3d";

/// The names of the profiles a vendor preset with its own include resolves to.
fn resolved() -> Vec<String> {
    let library = SystemProfileLibrary::open(&support::system_dir());
    let child = Preset::named(CHILD)
        .with_text(INHERITS_KEY, PARENT)
        .with(INCLUDE_KEY, vec![OWN_TEMPLATE.to_string()]);
    let chain = library.resolve(&child).unwrap_or_default();
    chain.iter().map(|layer| layer.name().to_string()).collect()
}

#[test]
fn library_own_include_is_not_followed() {
    let names = resolved();

    let followed = names.iter().any(|name| name == OWN_TEMPLATE);

    assert!(
        !followed,
        "the preset's own template is left out: {names:?}"
    );
}

#[test]
fn library_own_include_spares_the_parents_templates() {
    let names = resolved();

    let kept = names.iter().any(|name| name == PARENT_TEMPLATE);

    assert!(kept, "the parent's template is still resolved: {names:?}");
}
