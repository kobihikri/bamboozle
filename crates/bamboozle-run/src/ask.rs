use crate::brought::Brought;
use crate::event::Event;
use crate::maker::Maker;
use crate::port_catalogue::Catalogue;
use crate::ports::Ports;
use crate::walk::Walk;

/// Asking: names every vendor and hears what to do and whose filaments. No
/// answer means the person left.
pub(crate) fn ask(walk: &mut Walk) -> Option<Event> {
    let vendors = walk.ports.catalogues.iter();
    let makers = vendors.map(|vendor| Maker {
        name: vendor.vendor().to_string(),
        brought: brought(walk.ports, *vendor),
    });
    let makers: Vec<Maker> = makers.collect();
    let answered = walk.ports.face.ask(&makers);
    let event = [Event::Quit, Event::Answered][usize::from(answered.is_some())];
    walk.asked = answered.unwrap_or_default();
    Some(event)
}

/// The file the person brings for this vendor, when the tool looks for one.
fn brought(ports: &Ports, vendor: &dyn Catalogue) -> Option<Brought> {
    let folder = ports.acquisition.folder(vendor)?;
    Some(Brought {
        file: vendor.package_name().to_string(),
        page: vendor.page().to_string(),
        folder: folder.display().to_string(),
    })
}
