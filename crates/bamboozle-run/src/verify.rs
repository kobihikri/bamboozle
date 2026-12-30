use crate::apply::named;
use crate::call::{call, Asked};
use crate::event::Event;
use crate::walk::Walk;

const VERIFYING: &str = "checking what was written";

/// Verifying: asks the writer once whether the folder holds each change of
/// the plan, keeps the names of those it does, and ends by whether all do.
/// A plan that asked for nothing holds as it stands and asks nothing.
pub(crate) fn verify(walk: &mut Walk) -> Option<Event> {
    if walk.plan.changes.is_empty() {
        return Some(Event::AllHeld);
    }
    let kept = answers(walk);
    let changes = walk.plan.changes.iter().zip(kept);
    let held = changes.filter(|(_, kept)| *kept);
    walk.held = held.map(|(change, _)| named(change).to_string()).collect();
    let all = walk.held.len() == walk.plan.changes.len();
    Some([Event::SomeFailed, Event::AllHeld][usize::from(all)])
}

/// The writer's answer per change; a refusal is kept with its reason and
/// counts as nothing held.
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
