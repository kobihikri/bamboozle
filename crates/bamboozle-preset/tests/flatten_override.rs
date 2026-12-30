//! Flattening lays a preset over its ancestry: what the child states wins,
//! and what it leaves out is kept from the parent.

use bamboozle_preset::Flattener;
use bamboozle_preset::{Preset, StudioFlattener};

const CHILD: &str = "Vendor ABS @BBL X1C";
const PARENT: &str = "Generic ABS @base";
const ROOT: &str = "fdm_filament_abs";
/// A key every layer states, and each layer's value for it.
const STATED_BY_ALL: &str = "filament_max_volumetric_speed";
const CHILD_SPEED: &str = "21";
const PARENT_SPEED: &str = "16";
const ROOT_SPEED: &str = "12";
/// A key only the root states.
const STATED_BY_ROOT: &str = "fan_min_speed";
const ROOT_FAN: &str = "35";

fn listed(value: &str) -> Vec<String> {
    vec![value.to_string()]
}

/// The child flattened over its parent and root, the chain handed nearest first.
fn flattened() -> Preset {
    let child = Preset::named(CHILD).with(STATED_BY_ALL, listed(CHILD_SPEED));
    let parent = Preset::named(PARENT).with(STATED_BY_ALL, listed(PARENT_SPEED));
    let root_speed = Preset::named(ROOT).with(STATED_BY_ALL, listed(ROOT_SPEED));
    let root = root_speed.with(STATED_BY_ROOT, listed(ROOT_FAN));
    StudioFlattener.flatten(&child, &[parent, root])
}

// contract: PRE-11
#[test]
fn flatten_override_child_wins() {
    let flat = flattened();

    let speed = listed(CHILD_SPEED);
    assert_eq!(
        flat.value(STATED_BY_ALL),
        Some(speed.as_slice()),
        "the child's value stands"
    );
    assert_eq!(
        flat.name(),
        CHILD,
        "and the flattened preset is the child's"
    );
}

// contract: PRE-12
#[test]
fn flatten_override_parent_kept() {
    let flat = flattened();

    let fan = listed(ROOT_FAN);
    assert_eq!(
        flat.value(STATED_BY_ROOT),
        Some(fan.as_slice()),
        "a key the child leaves out is kept"
    );
}
