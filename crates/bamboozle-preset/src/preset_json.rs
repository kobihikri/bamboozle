//! Studio's preset JSON read into a preset: the one module that speaks JSON.
//! Keys arrive in file order, a JSON string becomes a bare-string setting and
//! an array of strings a list; any other value is refused by its key.

use crate::Preset;
use serde_json::Value;

/// The key a preset's own name stands under.
/// Contract: docs/contracts/preset-files.md
pub const NAME_KEY: &str = "name";
/// The keys a preset names its ancestry under: the one parent it inherits
/// from, and the templates merged in ahead of its own values.
/// Contract: docs/contracts/preset-files.md
pub const INHERITS_KEY: &str = "inherits";
/// Contract: docs/contracts/preset-files.md
pub const INCLUDE_KEY: &str = "include";
/// The extension a preset file carries, in a bundle and on disk.
/// Contract: docs/contracts/preset-files.md
pub const PRESET_EXTENSION: &str = "json";
/// What each refusal reads as.
const NOT_JSON: &str = "not JSON";
const NOT_AN_OBJECT: &str = "the JSON is not an object";
const NEITHER: &str = "is neither a string nor a list of strings";

/// The preset a JSON object holds, or why it holds none.
/// Contract: docs/contracts/preset-files.md
pub fn preset_from_json(bytes: &[u8]) -> Result<Preset, String> {
    let parsed: Value =
        serde_json::from_slice(bytes).map_err(|error| format!("{NOT_JSON}: {error}"))?;
    let object = parsed
        .as_object()
        .ok_or_else(|| NOT_AN_OBJECT.to_string())?;
    let name = object.get(NAME_KEY).and_then(Value::as_str);
    let unwritten = Preset::named(name.unwrap_or_default());
    object.iter().try_fold(unwritten, written)
}

/// The string standing at a key of a JSON object, whatever else the object
/// holds; nothing when the bytes are no object or the key holds no string.
/// Contract: docs/contracts/preset-files.md
pub fn json_text(bytes: &[u8], key: &str) -> Option<String> {
    let parsed: Value = serde_json::from_slice(bytes).ok()?;
    let found = parsed.get(key)?;
    found.as_str().map(str::to_string)
}

/// The string standing at a key inside one section of a JSON object; nothing
/// when the section is absent or the key holds no string there.
/// Contract: docs/contracts/preset-files.md
pub fn json_text_within(bytes: &[u8], section: &str, key: &str) -> Option<String> {
    let parsed: Value = serde_json::from_slice(bytes).ok()?;
    let held = parsed.get(section)?;
    held.get(key)?.as_str().map(str::to_string)
}

/// The preset with one more setting written from a JSON member.
fn written(preset: Preset, (key, value): (&String, &Value)) -> Result<Preset, String> {
    match value {
        Value::String(text) => Ok(preset.with_text(key, text)),
        Value::Array(items) => Ok(preset.with(key, strings(key, items)?)),
        _ => Err(refused(key)),
    }
}

/// A JSON array as a list of strings, refused when any member is not one.
fn strings(key: &str, items: &[Value]) -> Result<Vec<String>, String> {
    let texts = items.iter().map(|item| item.as_str().map(str::to_string));
    texts.map(|text| text.ok_or_else(|| refused(key))).collect()
}

fn refused(key: &str) -> String {
    format!("{key} {NEITHER}")
}
