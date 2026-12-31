//! What the guided face makes of what the run hands it.

use bamboozle_run::{Change, Record, Refusal};

/// The call that writes one change: its port, then its operation.
const WRITING: &str = "writer apply";

/// Whether a call was one that writes a change.
pub(crate) fn writes(record: &Record) -> bool {
    WRITING.split_once(' ') == Some((record.port, record.operation))
}

/// A failure as the view keeps it: the change's name and why.
pub(crate) fn reason(failure: &(String, Refusal)) -> (String, String) {
    (failure.0.clone(), failure.1.reason.clone())
}

/// The name of the preset a change adds.
pub(crate) fn added(change: &Change) -> Option<String> {
    match change {
        Change::Add(preset) => Some(preset.name.clone()),
        Change::Remove(_) => None,
    }
}

/// The name of the preset a change removes.
pub(crate) fn removed(change: &Change) -> Option<String> {
    match change {
        Change::Remove(name) => Some(name.clone()),
        Change::Add(_) => None,
    }
}
