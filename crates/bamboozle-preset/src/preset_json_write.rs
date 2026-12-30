//! A preset written as the JSON Studio writes: one object, keys in the
//! preset's own order, four spaces a level, no line after the closing brace.
//!
//! The text is serialised once and each line re-indented once: linear in
//! the size of the preset.

use crate::Preset;
use serde_json::Value;

/// How many of Studio's indent columns stand for each column the
/// serialiser writes.
const COLUMNS_PER_COLUMN: usize = 2;
const LINE_END: &str = "\n";
const INDENT: &str = " ";
/// What a preset that cannot be serialised is refused as.
const NOT_WRITTEN: &str = "the preset could not be written as JSON";

/// The JSON text of a preset, or why it could not be written.
/// Contract: docs/contracts/preset-files.md
pub fn preset_to_json(preset: &Preset) -> Result<String, String> {
    let members = preset
        .keys()
        .map(|key| (key.to_string(), member(preset, key)));
    let object = Value::Object(members.collect());
    let narrow = serde_json::to_string_pretty(&object);
    let text = narrow.map_err(|error| format!("{NOT_WRITTEN}: {error}"))?;
    let lines: Vec<String> = text.lines().map(widened).collect();
    Ok(lines.join(LINE_END))
}

/// One setting as JSON: a bare string as a string, a list as a list.
fn member(preset: &Preset, key: &str) -> Value {
    let list = preset.value(key).unwrap_or_default().iter();
    match preset.text(key) {
        Some(text) => Value::String(text.to_string()),
        None => Value::Array(list.cloned().map(Value::String).collect()),
    }
}

/// One serialised line at Studio's indent. A line's leading spaces are its
/// indent alone: a line break inside a string is written escaped.
fn widened(line: &str) -> String {
    let body = line.trim_start();
    let depth = line.len() - body.len();
    format!("{}{body}", INDENT.repeat(depth * COLUMNS_PER_COLUMN))
}

/// One journal row as a single line of JSON, its fields in the order given.
/// Contract: docs/contracts/preset-files.md
pub fn json_row(fields: &[(&str, &str)]) -> String {
    let members = fields
        .iter()
        .map(|(name, text)| (name.to_string(), stated(text)));
    Value::Object(members.collect()).to_string()
}

/// A piece of text as a JSON string.
fn stated(text: &str) -> Value {
    Value::String(text.to_string())
}
