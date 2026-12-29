//! One filament preset: its name and its settings, each setting a list of
//! strings, as Studio's preset files hold them.

use std::collections::BTreeMap;

/// A filament preset as a value: nothing here reads a file or knows a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    name: String,
    values: BTreeMap<String, Vec<String>>,
}

impl Preset {
    /// A preset of this name carrying no setting yet.
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_string(),
            values: BTreeMap::new(),
        }
    }

    /// The preset's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The same preset with one setting written, replacing any earlier value.
    pub fn with(mut self, key: &str, value: Vec<String>) -> Self {
        self.values.insert(key.to_string(), value);
        self
    }

    /// The setting standing at a key, or nothing when none was written.
    pub fn value(&self, key: &str) -> Option<&[String]> {
        self.values.get(key).map(Vec::as_slice)
    }
}
