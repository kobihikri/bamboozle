use crate::call::{call, Asked};
use crate::change::Change;
use crate::event::Event;
use crate::fate::Fate;
use crate::refusal::Refusal;
use crate::walk::Walk;

/// Applying: has each change of the approved plan that is not done yet
/// made, in the plan's order, and keeps what became of each. A change that
/// is refused is kept with its reason and the others are still tried. After each change the person may stop the work: the change
/// in flight is finished and the rest stay not tried.
pub(crate) fn apply(walk: &mut Walk) -> Option<Event> {
    let open = |place: &usize| walk.fates[*place] != Fate::Done;
    let open: Vec<usize> = (usize::MIN..walk.fates.len()).filter(open).collect();
    for place in open {
        let made = had(walk, place).and_then(|()| written(walk, place));
        walk.fates[place] = made.map_or_else(Fate::Failed, |()| Fate::Done);
        fail(walk, place);
        if walk.ports.face.stopped() {
            return Some(Event::Stopped);
        }
    }
    Some(Event::AllTried)
}

/// Has the file of the filament this change adds: asks its vendor for the
/// preset and puts it in the plan in place of its name alone.
fn had(walk: &mut Walk, place: usize) -> Result<(), Refusal> {
    if let Some(tick) = walk.adds.get(place) {
        let (vendor, package) = &walk.shelves[walk.owners[tick.offer]];
        let wanted = (&walk.offers[tick.offer], tick.nozzle.as_str());
        let asked = || vendor.preset(package, wanted);
        let preset = call(walk.ports, Asked::Preset, asked)?;
        walk.plan.changes[place] = Change::Add(preset);
    }
    Ok(())
}

/// Asks the writer for one change of the plan.
fn written(walk: &Walk, place: usize) -> Result<(), Refusal> {
    let change = &walk.plan.changes[place];
    let asked = || walk.ports.writer.apply(&walk.studio, change);
    call(walk.ports, Asked::Apply, asked).map(|_| ())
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
