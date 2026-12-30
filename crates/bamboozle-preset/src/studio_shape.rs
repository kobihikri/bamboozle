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

const LISTS: &str = include_str!("../../../data/studio/filament-list-keys.txt");
const POINT: char = '.';
const ZERO: char = '0';

/// Whether Studio writes this key as a list, whatever a profile wrote.
pub fn listed(key: &str) -> bool {
    LISTS.lines().any(|line| line == key)
}

/// One value as Studio writes it: a decimal number loses its trailing zeros,
/// and anything else stands as it is.
pub fn written(value: &str) -> String {
    let decimal = value.contains(POINT) && value.parse::<f64>().is_ok();
    let trimmed = value.trim_end_matches(ZERO).trim_end_matches(POINT);
    let shown = if decimal { trimmed } else { value };
    shown.to_string()
}
