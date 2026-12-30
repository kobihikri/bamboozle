use crate::call::{call, Asked};
use crate::change::Change;
use crate::event::Event;
use crate::fate::Fate;
use crate::walk::Walk;

/// Applying: asks the writer for each change of the plan the person
/// approved, in the plan's order, and keeps what became of each. A change
/// the writer refuses is kept with its reason and the others are still
/// tried; a plan with no change asks the writer nothing.
pub(crate) fn apply(walk: &mut Walk) -> Option<Event> {
    let changes = walk.plan.changes.clone();
    for (place, change) in changes.iter().enumerate() {
        let asked = || walk.ports.writer.apply(&walk.studio, change);
        let written = call(walk.ports, Asked::Apply, asked);
        walk.fates[place] = written.map_or_else(Fate::Failed, |_| Fate::Done);
        fail(walk, place);
    }
    Some(Event::AllTried)
}

/// Lists a change among the failures when its fate is a failure.
pub(crate) fn fail(walk: &mut Walk, place: usize) {
    if let Fate::Failed(refusal) = &walk.fates[place] {
        let name = named(&walk.plan.changes[place]).to_string();
        walk.failed.push((name, refusal.clone()));
    }
}

/// The name a change goes by: the preset it adds or removes.
pub(crate) fn named(change: &Change) -> &str {
    match change {
        Change::Add(preset) => &preset.name,
        Change::Remove(name) => name,
    }
}
