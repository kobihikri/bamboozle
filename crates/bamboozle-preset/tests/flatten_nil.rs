//! A `nil` slot in a per-variant value means "what stands below for this
//! variant"; where nothing below states a value, the `nil` is kept.

use bamboozle_preset::Flattener;
use bamboozle_preset::{Preset, StudioFlattener, NIL, VARIANT_KEY};

const CHILD: &str = "Vendor PLA @BBL A1";
const PARENT: &str = "Generic PLA @BBL A1";
const VARIANTS: [&str; 2] = ["Bowden Standard", "Bowden High Flow"];
/// A key Studio merges per variant: the child states one slot and leaves one nil.
const MERGED_KEY: &str = "filament_flush_temp";
const CHILD_STATED: &str = "230";
const PARENT_VALUES: [&str; 2] = ["210", "215"];
/// A key Studio replaces whole, nil in every layer.
const SILENT_KEY: &str = "filament_retraction_speed";

fn listed(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn layer(name: &str, merged: &[&str]) -> Preset {
    let varied = Preset::named(name).with(VARIANT_KEY, listed(&VARIANTS));
    let silent = varied.with(SILENT_KEY, listed(&[NIL, NIL]));
    silent.with(MERGED_KEY, listed(merged))
}

fn flattened() -> Preset {
    let child = layer(CHILD, &[CHILD_STATED, NIL]);
    StudioFlattener.flatten(&child, &[layer(PARENT, &PARENT_VALUES)])
}

// contract: PRE-9
#[test]
fn flatten_nil_falls_back_to_parent() {
    let flat = flattened();

    let [_, parent_high_flow] = PARENT_VALUES;
    let expected = listed(&[CHILD_STATED, parent_high_flow]);
    assert_eq!(
        flat.value(MERGED_KEY),
        Some(expected.as_slice()),
        "a nil slot takes the parent's value"
    );
}

// contract: PRE-10
#[test]
fn flatten_nil_kept_where_chain_is_silent() {
    let flat = flattened();

    let silent = listed(&[NIL, NIL]);
    assert_eq!(
        flat.value(SILENT_KEY),
        Some(silent.as_slice()),
        "no value is invented for a nil the chain never fills"
    );
}
