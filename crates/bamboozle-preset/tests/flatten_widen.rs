//! A layer naming nozzle variants the layer below lacks widens the preset:
//! every per-variant value below gains a slot for each new variant, as Studio
//! writes them, and a layer naming no new variant widens nothing.

use bamboozle_preset::Flattener;
use bamboozle_preset::{Preset, StudioFlattener, NIL, VARIANT_KEY};

const CHILD: &str = "Vendor TPU @BBL H2C";
const WIDE: &str = "template_two_nozzles";
const ROOT: &str = "fdm_filament_tpu";
const FIRST: &str = "Nozzle One";
const SECOND: &str = "Nozzle Two";
/// A per-variant key every layer states.
const STATED: &str = "filament_bridge_speed";
const ROOT_SPEED: &str = "25";
const WIDE_SPEED_SECOND: &str = "30";
const CHILD_SPEED: &str = "20";
/// A per-variant key only the one-variant root states.
const ROOT_ONLY: &str = "filament_adaptive_volumetric_speed";
const ROOT_ADAPTIVE: &str = "3";

fn listed(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn layer(name: &str, variants: &[&str], speed: &[&str]) -> Preset {
    let varied = Preset::named(name).with(VARIANT_KEY, listed(variants));
    varied.with(STATED, listed(speed))
}

fn root() -> Preset {
    layer(ROOT, &[FIRST], &[ROOT_SPEED]).with(ROOT_ONLY, listed(&[ROOT_ADAPTIVE]))
}

// contract: PRE-15
#[test]
fn flatten_widen_adds_a_slot_for_each_new_variant() {
    let wide = layer(WIDE, &[FIRST, SECOND], &[ROOT_SPEED, WIDE_SPEED_SECOND]);
    let child = layer(CHILD, &[FIRST, SECOND], &[CHILD_SPEED, NIL]);

    let flat = StudioFlattener.flatten(&child, &[wide, root()]);

    let keys = [VARIANT_KEY, STATED, ROOT_ONLY];
    let values = keys.map(|key| flat.value(key).map(<[String]>::to_vec));
    let variants = listed(&[FIRST, SECOND]);
    let speed = listed(&[CHILD_SPEED, WIDE_SPEED_SECOND]);
    let adaptive = listed(&[ROOT_ADAPTIVE, ROOT_ADAPTIVE]);
    assert_eq!(values, [Some(variants), Some(speed), Some(adaptive)]);
}

// contract: PRE-16
#[test]
fn flatten_widen_spares_a_layer_naming_no_new_variant() {
    let child = layer(CHILD, &[FIRST], &[CHILD_SPEED]);

    let flat = StudioFlattener.flatten(&child, &[root()]);

    let adaptive = listed(&[ROOT_ADAPTIVE]);
    let kept = flat.value(ROOT_ONLY);
    assert_eq!(kept, Some(adaptive.as_slice()), "one variant, one slot");
}
