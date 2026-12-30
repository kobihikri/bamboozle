use crate::event::Event;
use crate::port_catalogue::Catalogue;
use crate::printer::Printer;
use crate::refusal::Refusal;
use crate::studio::Studio;
use crate::walk::Walk;

const LOOKING: &str = "looking for Studio and the vendors' filaments";

/// Looking: finds Studio, its printers, each vendor's offers and what this
/// tool installed; a port that refuses fails the look with its reason.
pub(crate) fn look(walk: &mut Walk) -> Option<Event> {
    match read(walk) {
        Ok(()) => Some(Event::Found),
        Err(refusal) => {
            walk.failed.push((LOOKING.to_string(), refusal));
            Some(Event::Refused)
        }
    }
}

fn read(walk: &Walk) -> Result<(), Refusal> {
    let (studio, printers) = studio(walk)?;
    let mut vendors = walk.ports.catalogues.iter();
    vendors.try_for_each(|vendor| gather(walk, *vendor, &printers))?;
    let installed = walk.ports.recorder.installed(&studio);
    installed.map(|_| ())
}

fn studio(walk: &Walk) -> Result<(Studio, Vec<Printer>), Refusal> {
    let (studio, _) = walk.ports.locator.find()?;
    let (printers, _) = walk.ports.locator.printers(&studio)?;
    Ok((studio, printers))
}

/// Says whose files a vendor's are and where they come from, and only then
/// asks for them and reads what the vendor offers.
fn gather(walk: &Walk, vendor: &dyn Catalogue, printers: &[Printer]) -> Result<(), Refusal> {
    let ports = walk.ports;
    let whose = ports.acquisition.whose(vendor);
    ports.face.announce(&vendor.hosts(), &whose);
    let (package, _) = ports.acquisition.package(vendor)?;
    let offers = vendor.offers(&package, printers);
    offers.map(|_| ())
}
