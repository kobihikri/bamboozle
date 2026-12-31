use std::path::PathBuf;

use crate::answer::Answer;
use crate::past_run::PastRun;
use crate::record::Record;
use crate::refusal::Refusal;
use crate::studio::Studio;

/// Keeps the audit of a run: one line for every call a strategy answered.
/// Contract: docs/contracts/recorder.md
pub trait Recorder {
    /// Appends one record; a record that cannot be kept is a refusal.
    fn keep(&self, record: &Record) -> Result<(), Refusal>;
    /// The audit file's full path.
    fn path(&self) -> PathBuf;
    /// The names of the presets this tool installed in that Studio.
    fn installed(&self, studio: &Studio) -> Answer<Vec<String>>;
    /// What the runs before this one did, newest first.
    fn past(&self) -> Answer<Vec<PastRun>>;
}
