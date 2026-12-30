//! The journal the command keeps: one line of JSON for each decision, written
//! to the file the command line named, or nowhere when it named none.

use bamboozle_preset::{json_row, Preset, Refusal, ID_KEY, PRESET_EXTENSION};
use std::cell::{Cell, RefCell};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The fields of a row.
const DECISION: &str = "decision";
const PRESET: &str = "preset";
const PARENT: &str = "parent";
const FILE: &str = "file";
const ENTRY: &str = "entry";
const REASON: &str = "reason";
/// What a row can say was decided, beyond the stage that placed a file.
const RESOLVED: &str = "resolved";
const IDENTIFIED: &str = "identified";
const REFUSED: &str = "refused";

/// The one journal every stage of the command records through.
pub struct JsonLines {
    sink: RefCell<Box<dyn Write>>,
    lost: Cell<bool>,
}

/// Where a preset's file stands in a folder.
pub fn preset_path(dir: &Path, preset: &Preset) -> PathBuf {
    dir.join(format!("{}.{PRESET_EXTENSION}", preset.name()))
}

impl JsonLines {
    /// A journal appended to this file, or kept nowhere when none is named.
    pub fn to(file: Option<&Path>) -> io::Result<Self> {
        let appending = |file| OpenOptions::new().create(true).append(true).open(file);
        let sink: Box<dyn Write> = match file.map(appending) {
            Some(opened) => Box::new(opened?),
            None => Box::new(io::sink()),
        };
        let lost = Cell::new(false);
        Ok(Self {
            sink: RefCell::new(sink),
            lost,
        })
    }

    /// Whether every row so far reached the journal.
    pub fn kept(&self) -> bool {
        !self.lost.get()
    }

    fn row(&self, fields: &[(&str, &str)]) {
        let line = json_row(fields);
        let written = writeln!(self.sink.borrow_mut(), "{line}");
        self.lost.set(self.lost.get() || written.is_err());
    }

    /// One ancestor found for a preset.
    pub fn resolved(&self, preset: &Preset, parent: &Preset) {
        let found = [
            (DECISION, RESOLVED),
            (PRESET, preset.name()),
            (PARENT, parent.name()),
        ];
        self.row(&found);
    }

    /// A standalone preset and the filament id it was given.
    pub fn identified(&self, preset: &Preset) {
        let id = preset.text(ID_KEY).unwrap_or_default();
        self.row(&[
            (DECISION, IDENTIFIED),
            (PRESET, preset.name()),
            (ID_KEY, id),
        ]);
    }

    /// A preset's file placed, or planned: the decision is the stage's name.
    pub fn placed(&self, decision: &str, file: &Path) {
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        let path = file.to_string_lossy();
        self.row(&[(DECISION, decision), (PRESET, &name), (FILE, &path)]);
    }

    /// Why the import stopped.
    pub fn refused(&self, refusal: &Refusal) {
        let why = [
            (DECISION, REFUSED),
            (ENTRY, refusal.entry()),
            (REASON, refusal.reason()),
        ];
        self.row(&why);
    }
}
