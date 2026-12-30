use crate::event::Event;
use crate::fate::Fate;
use crate::plan_of::plan_of;
use crate::verdict::Verdict;
use crate::wait::closed;
use crate::walk::Walk;

/// Reviewing: turns the ticks into a plan, shows it with the folder it
/// touches, and moves on by what the person says to it.
pub(crate) fn review(walk: &mut Walk) -> Option<Event> {
    walk.plan = plan_of(walk);
    walk.fates = vec![Fate::NotTried; walk.plan.changes.len()];
    if !walk.failed.is_empty() {
        return Some(Event::Refused);
    }
    let said = walk.ports.face.review(&walk.plan, &walk.studio.filaments);
    Some(match said {
        Verdict::Approved => approved(walk),
        Verdict::Back => Event::WentBack,
        Verdict::Quit => Event::Quit,
    })
}

/// An approval goes straight on only while Studio is seen closed.
fn approved(walk: &Walk) -> Event {
    [Event::ApprovedWhileOpen, Event::Approved][usize::from(closed(walk))]
}
