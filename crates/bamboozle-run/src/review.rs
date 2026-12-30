use crate::event::Event;
use crate::plan_of::plan_of;
use crate::verdict::Verdict;
use crate::walk::Walk;

/// Reviewing: turns the ticks into a plan, shows it with the folder it
/// touches, and moves on by what the person says to it.
pub(crate) fn review(walk: &mut Walk) -> Option<Event> {
    walk.plan = plan_of(walk);
    let said = walk.ports.face.review(&walk.plan, &walk.studio.filaments);
    Some(match said {
        Verdict::Approved => Event::Approved,
        Verdict::Back => Event::WentBack,
        Verdict::Quit => Event::Quit,
    })
}
