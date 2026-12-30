use crate::event::Event;
use crate::walk::Walk;

/// Verifying: a plan that asked for nothing holds as it stands.
pub(crate) fn verify(walk: &mut Walk) -> Option<Event> {
    let nothing = walk.plan.changes.is_empty();
    nothing.then_some(Event::AllHeld)
}
