//! What the guided face makes of what the run hands it.

use bamboozle_run::Change;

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
