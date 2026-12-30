//! Studio's per-variant merge: for the keys Studio lists, a layer's values
//! are written into the preset below by extruder variant name, so the result
//! keeps the variants of the preset below and each named slot takes the
//! layer's value. Every other key is replaced whole.
//!
//! Each slot below is matched by a scan of the layer's variant names:
//! quadratic in the variant count, which is a handful.

use crate::Preset;
use std::iter;

/// The key naming a preset's extruder variants, one per slot of a per-variant value.
/// Contract: docs/contracts/preset-files.md
pub const VARIANT_KEY: &str = "filament_extruder_variant";
/// What a slot holds when it states nothing of its own for its variant.
/// Contract: docs/contracts/preset-files.md
pub const NIL: &str = "nil";
/// The keys Studio merges per variant, and those among them it replaces whole.
const PER_VARIANT_KEYS: &str =
    include_str!("../../../data/studio/filament-options-with-variant.txt");
const WHOLE_VALUE_KEYS: &str =
    include_str!("../../../data/studio/filament-extruder-override-keys.txt");
/// A key Studio was seen to replace whole though its list names it.
const SEEN_WHOLE_KEYS: &str =
    include_str!("../../../data/studio/filament-keys-replaced-whole-observed.txt");

/// What a layer's list leaves standing at a key over the preset below it.
pub fn laid_over(below: &Preset, layer: &Preset, key: &str) -> Vec<String> {
    let stated = spread(layer, key);
    let names = layer.value(VARIANT_KEY).filter(|_| by_variant(key));
    let named = names.map(|names| (names, stated.as_slice()));
    let merged = named.and_then(|named| aligned(below, named, key));
    merged.unwrap_or(stated)
}

/// A layer's value at a key; one shorter than the variants the layer names
/// has its first slot repeated for the variants it leaves out.
fn spread(layer: &Preset, key: &str) -> Vec<String> {
    let value = layer.value(key).unwrap_or_default();
    let names = layer.value(VARIANT_KEY).map_or(usize::MIN, <[String]>::len);
    let varied = key != VARIANT_KEY && listed(PER_VARIANT_KEYS, key);
    let first = value.first().filter(|_| varied).cloned();
    let missing = names.saturating_sub(value.len());
    let padding = first
        .into_iter()
        .flat_map(|slot| iter::repeat_n(slot, missing));
    value.iter().cloned().chain(padding).collect()
}

/// Whether a list of keys, one to a line, names this key.
fn listed(keys: &str, key: &str) -> bool {
    keys.lines().any(|line| line == key)
}

/// The preset below made as wide as the layer over it: for each variant the
/// layer names and it lacks, its variant names gain that name and every
/// per-variant value it states gains a slot repeating its first.
pub fn widened(below: Preset, layer: &Preset) -> Preset {
    let added = unnamed(&below, layer);
    let slots = below.value(VARIANT_KEY).map_or(usize::MIN, <[String]>::len);
    let varied = below.keys().filter(|key| by_variant(key));
    let keys: Vec<String> = varied.map(str::to_string).collect();
    let sizes = (slots, added.len());
    let padded = keys
        .iter()
        .fold(below, |preset, key| repeated(preset, key, sizes));
    extended(padded, added)
}

/// The variants a layer names that the preset below, having variants, lacks.
fn unnamed(below: &Preset, layer: &Preset) -> Vec<String> {
    let standing = below.value(VARIANT_KEY).unwrap_or_default();
    let named = layer.value(VARIANT_KEY).unwrap_or_default();
    let fresh = named.iter().filter(|name| !standing.contains(name));
    fresh.filter(|_| !standing.is_empty()).cloned().collect()
}

/// A value holding a slot per standing variant, its first slot repeated for
/// each added variant; any other value is left as it stands.
fn repeated(preset: Preset, key: &str, (slots, added): (usize, usize)) -> Preset {
    let Some(value) = preset.value(key) else {
        return preset;
    };
    let silent = value.iter().all(|slot| slot == NIL);
    let fits = key != VARIANT_KEY && value.len() == slots && !silent;
    let first = value.first().filter(|_| fits).cloned();
    let padding = first
        .into_iter()
        .flat_map(|slot| iter::repeat_n(slot, added));
    let wider: Vec<String> = value.iter().cloned().chain(padding).collect();
    preset.with(key, wider)
}

/// The preset with the added variants named after those it already names.
fn extended(preset: Preset, added: Vec<String>) -> Preset {
    let standing = preset.value(VARIANT_KEY).unwrap_or_default();
    let names: Vec<String> = standing.iter().cloned().chain(added).collect();
    if names.len() == standing.len() {
        return preset;
    }
    preset.with(VARIANT_KEY, names)
}

/// Whether Studio merges this key slot by slot rather than whole.
fn by_variant(key: &str) -> bool {
    let whole = listed(WHOLE_VALUE_KEYS, key) || listed(SEEN_WHOLE_KEYS, key);
    listed(PER_VARIANT_KEYS, key) && !whole
}

/// The value below with each variant the layer names overwritten; nothing
/// when either side lacks its variants or the value below has no slot per variant.
fn aligned(below: &Preset, named: (&[String], &[String]), key: &str) -> Option<Vec<String>> {
    let (below_variants, standing) = slotted(below, key)?;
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
