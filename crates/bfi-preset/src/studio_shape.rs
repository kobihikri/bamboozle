//! The shape Studio gives a filament preset it saves: its own default for
//! each option a profile chain may leave unstated, and none of the keys it
//! does not save. Both lists are read off a filament Studio itself wrote.

use crate::preset_json::preset_from_json;
use crate::Preset;

const DEFAULTS: &str = include_str!("../../../data/studio/filament-standalone-defaults.json");
const NOT_SAVED: &str = include_str!("../../../data/studio/filament-keys-not-saved.txt");
/// What the defaults are named should their own file not read as a preset.
const UNREAD: &str = "Studio defaults, unread";

/// Studio's defaults as a preset, the lowest layer of every flattened preset.
pub fn defaults() -> Preset {
    let read = preset_from_json(DEFAULTS.as_bytes());
    read.unwrap_or_else(|_| Preset::named(UNREAD))
}

/// Whether Studio writes this key into a filament preset it saves.
pub fn saved(key: &str) -> bool {
    !NOT_SAVED.lines().any(|line| line == key)
}
