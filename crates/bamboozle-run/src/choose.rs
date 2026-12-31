use crate::chosen::Chosen;
use crate::event::Event;
use crate::walk::Walk;

/// Choosing: asks the face which of the offers the person wants, with what
/// is installed already. Ticks, and names to remove, move the run on; the person may also go back
/// or leave.
pub(crate) fn choose(walk: &mut Walk) -> Option<Event> {
    let chosen = walk.ports.face.choose(&walk.offers, &walk.installed);
    match chosen {
        Chosen::Ticks(ticks) => {
            walk.ticks = ticks;
            walk.gone.clear();
            Some(Event::Continued)
        }
        Chosen::Gone(names) => {
            walk.ticks.clear();
            walk.gone = names;
            Some(Event::Continued)
        }
        Chosen::Back => Some(Event::WentBack),
        Chosen::Left => Some(Event::Quit),
    }
}
