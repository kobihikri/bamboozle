use crate::event::Event;
use crate::walk::Walk;

/// Choosing: asks the face which of the offers the person wants, with what
/// is installed already. Ticks move the run on; no answer means the person
/// left.
pub(crate) fn choose(walk: &mut Walk) -> Option<Event> {
    let chosen = walk.ports.face.choose(&walk.offers, &walk.installed);
    match chosen {
        Some(ticks) => {
            walk.ticks = ticks;
            Some(Event::Continued)
        }
        None => Some(Event::Quit),
    }
}
