//! The records a JSON document lists under one key, read as their text
//! fields. This is the reading Studio's own settings file needs: it is no
//! preset, and it may carry a line after its JSON, which is left unread.
//!
//! One pass over the listed objects: linear in the fields they hold.

use serde_json::{Deserializer, Value};
use std::collections::BTreeMap;

/// One record: its text fields by name.
pub type Record = BTreeMap<String, String>;

/// The records a document lists under a key, in the order listed; none when
/// the document does not read or the key lists nothing.
pub fn records(document: &[u8], key: &str) -> Vec<Record> {
    let mut values = Deserializer::from_slice(document).into_iter::<Value>();
    let whole = values.next().and_then(Result::ok);
    let held = whole.as_ref().and_then(|whole| whole.get(key));
    let listed = held.and_then(Value::as_array);
    listed.into_iter().flatten().map(record).collect()
}

/// The text fields of one listed object; a field that is no text is left out.
fn record(value: &Value) -> Record {
    let fields = value.as_object().into_iter().flatten();
    let texts = fields.filter_map(|(name, held)| Some((name.clone(), held.as_str()?.to_string())));
    texts.collect()
}
