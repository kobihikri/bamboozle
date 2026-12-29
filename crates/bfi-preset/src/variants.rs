//! Studio's per-variant merge: for the keys Studio lists, a layer's values
//! are written into the preset below by extruder variant name, so the result
//! keeps the variants of the preset below and each named slot takes the
//! layer's value. Every other key is replaced whole.
//!
//! Each slot below is matched by a scan of the layer's variant names:
//! quadratic in the variant count, which is a handful.

use crate::Preset;

/// The key naming a preset's extruder variants, one per slot of a per-variant value.
pub const VARIANT_KEY: &str = "filament_extruder_variant";
/// What a slot holds when it states nothing of its own for its variant.
pub const NIL: &str = "nil";
/// The keys Studio merges per variant, and those among them it replaces whole.
const PER_VARIANT_KEYS: &str =
    include_str!("../../../data/studio/filament-options-with-variant.txt");
const WHOLE_VALUE_KEYS: &str =
    include_str!("../../../data/studio/filament-extruder-override-keys.txt");

/// What a layer's list leaves standing at a key over the preset below it.
pub fn laid_over(below: &Preset, layer: &Preset, key: &str) -> Vec<String> {
    let stated = layer.value(key).unwrap_or_default();
    let merged = by_variant(key).then(|| aligned(below, layer, key));
    merged.flatten().unwrap_or_else(|| stated.to_vec())
}

/// Whether Studio merges this key slot by slot rather than whole.
fn by_variant(key: &str) -> bool {
    let lists = |keys: &str| keys.lines().any(|line| line == key);
    lists(PER_VARIANT_KEYS) && !lists(WHOLE_VALUE_KEYS)
}

/// The value below with each variant the layer names overwritten; nothing
/// when either side lacks its variants or the value below has no slot per variant.
fn aligned(below: &Preset, layer: &Preset, key: &str) -> Option<Vec<String>> {
    let (below_variants, standing) = slotted(below, key)?;
    let named = slotted(layer, key)?;
    let slots = below_variants.iter().zip(standing);
    let merged = slots.map(|(variant, kept)| stated_for(named, variant).unwrap_or(kept).clone());
    (standing.len() == below_variants.len()).then(|| merged.collect())
}

/// A preset's variant names beside its value at a key.
fn slotted<'a>(preset: &'a Preset, key: &str) -> Option<(&'a [String], &'a [String])> {
    Some((preset.value(VARIANT_KEY)?, preset.value(key)?))
}

/// The value a layer states for one variant, when it names that variant and
/// its slot is not nil.
fn stated_for<'a>(named: (&'a [String], &'a [String]), variant: &str) -> Option<&'a String> {
    let (variants, values) = named;
    let at = variants.iter().position(|name| name == variant)?;
    values.get(at).filter(|value| *value != NIL)
}
