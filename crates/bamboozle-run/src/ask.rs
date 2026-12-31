use crate::event::Event;
use crate::maker::Maker;
use crate::walk::Walk;

/// Asking: names every vendor and hears what to do and whose filaments. No
/// answer means the person left.
pub(crate) fn ask(walk: &mut Walk) -> Option<Event> {
    let vendors = walk.ports.catalogues.iter();
    let makers = vendors.map(|vendor| Maker {
        name: vendor.vendor().to_string(),
    });
    let makers: Vec<Maker> = makers.collect();
    let answered = walk.ports.face.ask(&makers);
    let event = [Event::Quit, Event::Answered][usize::from(answered.is_some())];
    walk.asked = answered.unwrap_or_default();
    Some(event)
}
