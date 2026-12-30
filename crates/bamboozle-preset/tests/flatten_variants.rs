//! Per-variant values are merged by extruder variant name: the child's value
//! lands at the parent's slot of the same name, wherever the child listed it,
//! and a variant only the parent names keeps the parent's value.

use bamboozle_preset::Flattener;
use bamboozle_preset::{Preset, StudioFlattener, VARIANT_KEY};

const CHILD: &str = "Vendor PETG @BBL H2D";
const PARENT: &str = "Generic PETG @BBL H2D";
const STANDARD: &str = "Direct Drive Standard";
const HIGH_FLOW: &str = "Direct Drive High Flow";
const PARENT_ONLY: &str = "Direct Drive E3D High Flow";
/// A key Studio merges per variant, and each side's values for it.
const PER_VARIANT: &str = "nozzle_temperature_initial_layer";
const PARENT_STANDARD: &str = "250";
const PARENT_HIGH_FLOW: &str = "255";
const PARENT_THIRD: &str = "260";
const CHILD_STANDARD: &str = "240";
const CHILD_HIGH_FLOW: &str = "245";

fn listed(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// A child naming two variants, High Flow first, flattened over a parent naming three.
fn flattened() -> Preset {
    let parent_variants = listed(&[STANDARD, HIGH_FLOW, PARENT_ONLY]);
    let parent_values = listed(&[PARENT_STANDARD, PARENT_HIGH_FLOW, PARENT_THIRD]);
    let parent = Preset::named(PARENT).with(VARIANT_KEY, parent_variants);
    let child_variants = listed(&[HIGH_FLOW, STANDARD]);
    let child_values = listed(&[CHILD_HIGH_FLOW, CHILD_STANDARD]);
    let child = Preset::named(CHILD).with(VARIANT_KEY, child_variants);
    let layers = [parent.with(PER_VARIANT, parent_values)];
    StudioFlattener.flatten(&child.with(PER_VARIANT, child_values), &layers)
}

// contract: PRE-13
#[test]
fn flatten_variants_align_by_name() {
    let flat = flattened();

    let merged = flat.value(PER_VARIANT).unwrap_or_default();
    let variants = flat.value(VARIANT_KEY).unwrap_or_default();
    assert!(
        variants.starts_with(&listed(&[STANDARD, HIGH_FLOW])),
        "the variants stand in the parent's order: {variants:?}"
    );
    let named_by_child = [CHILD_STANDARD, CHILD_HIGH_FLOW];
    assert!(
        merged.starts_with(&listed(&named_by_child)),
        "each value sits at its variant's slot: {merged:?}"
    );
}

// contract: PRE-14
#[test]
fn flatten_variants_keep_unnamed() {
    let flat = flattened();

    let merged = flat.value(PER_VARIANT).unwrap_or_default();
    let variants = listed(&[STANDARD, HIGH_FLOW, PARENT_ONLY]);
    assert_eq!(
        flat.value(VARIANT_KEY),
        Some(variants.as_slice()),
        "the parent's variants all stand"
    );
    assert_eq!(
        merged.last().map(String::as_str),
        Some(PARENT_THIRD),
        "and the unnamed one keeps its value"
    );
}
