use std::path::Path;

use crate::files::Files;
use crate::package::Package;
use crate::preset::Preset;
use crate::record::Record;
use crate::studio::Studio;

/// What an answer says of the call that gave it: where its bytes came from,
/// where they went and the files it touched. An answer that says nothing
/// leaves the record as it stands.
pub(crate) trait Trace {
    fn trace(&self, _record: &mut Record) {}
}

impl Trace for bool {}
impl Trace for Preset {}
impl<T> Trace for Vec<T> {}

impl Trace for Studio {
    fn trace(&self, record: &mut Record) {
        record.source = shown(&self.data);
    }
}

impl Trace for Package {
    fn trace(&self, record: &mut Record) {
        record.source = self.source.clone();
    }
}

/// A write went to the folder its first file stands in, and every byte the
/// call reported was written.
impl Trace for Files {
    fn trace(&self, record: &mut Record) {
        let mut touched = self.created.iter().chain(&self.changed);
        let folder = touched.next().and_then(|file| file.parent());
        record.destination = folder.map(shown).unwrap_or_default();
        record.written = record.bytes;
        record.files = self.clone();
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}
