//! The records a JSON document lists under one key, read as their text
//! fields, and the texts a list nested in each record holds. This is the
//! reading Studio's own settings file and a vendor's index need: neither is a
//! preset, and the first may carry a line after its JSON, which is left unread.
//!
//! One pass over the listed objects: linear in the fields they hold.

use serde_json::{Deserializer, Value};
use std::collections::BTreeMap;

/// One record: its text fields by name.
/// Contract: docs/contracts/preset-files.md
pub type Record = BTreeMap<String, String>;

/// The records a document lists under a key, in the order listed; none when
/// the document does not read or the key lists nothing.
/// Contract: docs/contracts/preset-files.md
pub fn records(document: &[u8], key: &str) -> Vec<Record> {
    listed(document, key).iter().map(record).collect()
}

/// For each record a document lists under a key, in the order listed, the
/// texts one field holds across a list nested inside the record: `within`
/// names that list and that field. A record without the list gives no text.
/// Contract: docs/contracts/preset-files.md
pub fn nested_texts(document: &[u8], key: &str, within: (&str, &str)) -> Vec<Vec<String>> {
    let objects = listed(document, key);
    objects.iter().map(|object| texts(object, within)).collect()
}

/// What a document lists under a key: nothing when it does not read or the
/// key holds no list.
fn listed(document: &[u8], key: &str) -> Vec<Value> {
    let mut values = Deserializer::from_slice(document).into_iter::<Value>();
    let whole = values.next().and_then(Result::ok);
    let held = whole.as_ref().and_then(|whole| whole.get(key));
    held.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The text fields of one listed object; a field that is no text is left out.
fn record(value: &Value) -> Record {
    let fields = value.as_object().into_iter().flatten();
    let texts = fields.filter_map(|(name, held)| Some((name.clone(), held.as_str()?.to_string())));
    texts.collect()
}

/// The texts a field holds across the list an object nests; an item without
/// the field as text is left out.
fn texts(object: &Value, (list, field): (&str, &str)) -> Vec<String> {
    let nested = object.get(list).and_then(Value::as_array);
    let items = nested.into_iter().flatten();
    let held = items.filter_map(|item| item.get(field)?.as_str());
    held.map(str::to_string).collect()
}
