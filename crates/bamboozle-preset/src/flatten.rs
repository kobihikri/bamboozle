//! The flatten stage made real: a preset laid over its ancestry by Studio's
//! merge rules, so the result states every value itself.
//!
//! One pass over every setting of every layer: linear in the settings the
//! chain states, each written by a lookup in the preset being built.

use crate::ports::Flattener;
use crate::variants::{laid_over, widened};
use crate::Preset;
use std::iter;
use studio_shape::defaults;

#[path = "studio_shape.rs"]
pub(crate) mod studio_shape;

/// Flattens as Studio resolves a preset: the farthest ancestor first, each
/// nearer layer written over it, the preset itself last.
/// Contract: docs/contracts/preset-files.md
pub struct StudioFlattener;

impl Flattener for StudioFlattener {
    fn flatten(&self, preset: &Preset, chain: &[Preset]) -> Preset {
        let layers = chain.iter().rev().chain(iter::once(preset));
        let lowest = overlaid(Preset::named(preset.name()), &defaults());
        layers.fold(lowest, overlaid)
    }
}

/// The preset so far with one layer written over it: every key the layer
/// states replaces what stood, and every other key is kept.
fn overlaid(below: Preset, layer: &Preset) -> Preset {
    let wide = widened(below, layer);
    layer
        .keys()
        .fold(wide, |merged, key| stated(merged, layer, key))
}

/// The preset with one of a layer's settings written, as text or as a list.
fn stated(merged: Preset, layer: &Preset, key: &str) -> Preset {
    let list = laid_over(&merged, layer, key);
    match layer.text(key) {
        Some(text) => merged.with_text(key, text),
        None => merged.with(key, list),
    }
}
