//! What the guided face makes of what the run hands it.

use bamboozle_run::{Change, Chosen, Offer, Record, Refusal, Tick};

use crate::choosing::held;

/// The call that writes one change: its port, then its operation.
const WRITING: &str = "writer apply";
/// The call that gets one ticked filament, named the same way.
const GETTING: &str = "catalogue preset";

/// Whether a call was the one of this port and operation.
fn is(record: &Record, call: &str) -> bool {
    call.split_once(' ') == Some((record.port, record.operation))
}

/// Whether a call was one that writes a change.
pub(crate) fn writes(record: &Record) -> bool {
    is(record, WRITING)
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

/// How many of the ticked filaments came, which is none yet, and how many
/// have to be got; nothing when every one is installed already.
pub(crate) fn fresh(
    offers: &[Offer],
    chosen: &Chosen,
    installed: &[String],
) -> Option<(usize, usize)> {
    let Chosen::Ticks(ticks) = chosen else {
        return None;
    };
    let new = |tick: &&Tick| held(&offers[tick.offer], installed).is_none();
    let all = ticks.iter().filter(new).count();
    (all > usize::MIN).then_some((usize::MIN, all))
}

/// The same count after a finished call, one more when it got a filament.
pub(crate) fn arrived(getting: Option<(usize, usize)>, record: &Record) -> Option<(usize, usize)> {
    let one = usize::from(is(record, GETTING));
    getting.map(|(came, all)| (came + one, all))
}
