//! One filament preset: its name and its settings, each setting a list of
//! strings or one bare string, as Studio's preset files hold them.

use std::collections::BTreeSet;

/// A filament preset as a value: nothing here reads a file or knows a path.
/// Settings stand in the order they were written, so a preset written back
/// out diffs cleanly against the file it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
/// Contract: docs/contracts/preset-files.md
pub struct Preset {
    name: String,
    settings: Vec<(String, Vec<String>)>,
    texts: BTreeSet<String>,
}

impl Preset {
    /// A preset of this name carrying no setting yet.
    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_string(),
            settings: Vec::new(),
            texts: BTreeSet::new(),
        }
    }

    /// The preset's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The same preset with one list setting written: a key already standing
    /// keeps its place, a new one goes last.
    pub fn with(mut self, key: &str, value: Vec<String>) -> Self {
        self.texts.remove(key);
        self.put(key, value);
        self
    }

    /// The same preset with one bare-string setting written, placed as `with` places it.
    pub fn with_text(mut self, key: &str, text: &str) -> Self {
        self.put(key, vec![text.to_string()]);
        self.texts.insert(key.to_string());
        self
    }

    fn put(&mut self, key: &str, value: Vec<String>) {
        match self.settings.iter_mut().find(|(held, _)| held == key) {
            Some((_, standing)) => *standing = value,
            None => self.settings.push((key.to_string(), value)),
        }
    }

    /// The setting standing at a key, or nothing when none was written.
    pub fn value(&self, key: &str) -> Option<&[String]> {
        let found = self.settings.iter().find(|(held, _)| held == key);
        found.map(|(_, value)| value.as_slice())
    }

    /// The bare string standing at a key, or nothing when the key holds a list or nothing.
    pub fn text(&self, key: &str) -> Option<&str> {
        let written_as_text = self.texts.contains(key).then_some(key)?;
        self.value(written_as_text)?.first().map(String::as_str)
    }

    /// Every key, in the order the settings were written.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.settings.iter().map(|(key, _)| key.as_str())
    }
}
