use crate::chosen::Chosen;
use crate::event::Event;
use crate::walk::Walk;

/// Choosing: asks the face which of the offers the person wants, with what
/// is installed already. Ticks move the run on; the person may also go back
/// or leave.
pub(crate) fn choose(walk: &mut Walk) -> Option<Event> {
    let chosen = walk.ports.face.choose(&walk.offers, &walk.installed);
    match chosen {
        Chosen::Ticks(ticks) => {
            walk.ticks = ticks;
            Some(Event::Continued)
        }
        Chosen::Back => Some(Event::WentBack),
        Chosen::Left => Some(Event::Quit),
    }
}
