use crate::call::{call, Asked};
use crate::change::Change;
use crate::event::Event;
use crate::walk::Walk;

/// Applying: asks the writer for each change of the plan the person
/// approved, in the plan's order. A change the writer refuses is kept with
/// its reason and the others are still tried; a plan with no change asks
/// the writer nothing.
pub(crate) fn apply(walk: &mut Walk) -> Option<Event> {
    let changes = walk.plan.changes.clone();
    for change in &changes {
        let asked = || walk.ports.writer.apply(&walk.studio, change);
        let written = call(walk.ports, Asked::Apply, asked);
        if let Err(refusal) = written {
            walk.failed.push((named(change).to_string(), refusal));
        }
    }
    Some(Event::AllTried)
}

/// The name a change goes by: the preset it adds or removes.
pub(crate) fn named(change: &Change) -> &str {
    match change {
        Change::Add(preset) => &preset.name,
        Change::Remove(name) => name,
    }
}
