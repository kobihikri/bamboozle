use crate::apply::{fail, named};
use crate::call::{call, Asked};
use crate::event::Event;
use crate::fate::Fate;
use crate::refusal::Refusal;
use crate::walk::Walk;

const VERIFYING: &str = "checking what was written";
const NOT_FOUND: &str = "written, but not found in the folder afterwards";

/// Verifying: asks the writer once whether the folder holds each change of
/// the plan. A change that was written and is not found becomes a failure;
/// the names of those that hold are kept, and the run ends by whether all
/// do. A plan that asked for nothing holds as it stands and asks nothing.
pub(crate) fn verify(walk: &mut Walk) -> Option<Event> {
    if walk.plan.changes.is_empty() {
        return Some(Event::AllHeld);
    }
    let kept = answers(walk);
    for place in lost(walk, &kept) {
        let reason = NOT_FOUND.to_string();
        walk.fates[place] = Fate::Failed(Refusal {
            reason,
            way_on: None,
        });
        fail(walk, place);
    }
    walk.held = done(walk);
    let all = walk.held.len() == walk.plan.changes.len();
    Some([Event::SomeFailed, Event::AllHeld][usize::from(all)])
}

/// The places of the changes that were written and are not found.
fn lost(walk: &Walk, kept: &[bool]) -> Vec<usize> {
    let found = |place: &usize| kept.get(*place).copied().unwrap_or(false);
    let written = (usize::MIN..walk.fates.len()).filter(|place| walk.fates[*place] == Fate::Done);
    written.filter(|place| !found(place)).collect()
}

/// The names of the changes that were written and found.
fn done(walk: &Walk) -> Vec<String> {
    let both = walk.plan.changes.iter().zip(&walk.fates);
    let done = both.filter(|(_, fate)| **fate == Fate::Done);
    done.map(|(change, _)| named(change).to_string()).collect()
}

/// The writer's answer per change; a refusal is kept with its reason and
/// counts as nothing found.
fn answers(walk: &mut Walk) -> Vec<bool> {
    let asked = || walk.ports.writer.verify(&walk.studio, &walk.plan);
    match call(walk.ports, Asked::Verify, asked) {
        Ok(kept) => kept,
        Err(refusal) => {
            walk.failed.push((VERIFYING.to_string(), refusal));
            Vec::new()
        }
    }
}
