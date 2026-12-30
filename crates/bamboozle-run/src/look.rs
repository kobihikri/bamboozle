use crate::call::{call, Asked};
use crate::event::Event;
use crate::offer::Offer;
use crate::package::Package;
use crate::port_catalogue::Catalogue;
use crate::printer::Printer;
use crate::refusal::Refusal;
use crate::studio::Studio;
use crate::walk::Walk;

/// One vendor's package and what it offers.
type Shelf = (Package, Vec<Offer>);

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

fn read(walk: &mut Walk) -> Result<(), Refusal> {
    let (studio, printers) = studio(walk)?;
    let vendors = walk.ports.catalogues.iter();
    let shelves = vendors.map(|vendor| gather(walk, *vendor, &printers));
    let shelves: Result<Vec<Shelf>, Refusal> = shelves.collect();
    let asked = || walk.ports.recorder.installed(&studio);
    let installed = call(walk.ports, Asked::Installed, asked)?;
    stock(walk, shelves?);
    walk.installed = installed;
    walk.studio = studio;
    Ok(())
}

/// Keeps each vendor's package and offers, every offer with its vendor's
/// place; what an earlier look kept is dropped first.
fn stock(walk: &mut Walk, shelves: Vec<Shelf>) {
    walk.packages.clear();
    walk.offers.clear();
    walk.owners.clear();
    for (vendor, (package, offers)) in shelves.into_iter().enumerate() {
        walk.owners.extend(offers.iter().map(|_| vendor));
        walk.offers.extend(offers);
        walk.packages.push(package);
    }
}

fn studio(walk: &Walk) -> Result<(Studio, Vec<Printer>), Refusal> {
    let ports = walk.ports;
    let studio = call(ports, Asked::Find, || ports.locator.find())?;
    let asked = || ports.locator.printers(&studio);
    let printers = call(ports, Asked::Printers, asked)?;
    Ok((studio, printers))
}

/// Says whose files a vendor's are and where they come from, and only then
/// asks for them and reads what the vendor offers.
fn gather(walk: &Walk, vendor: &dyn Catalogue, printers: &[Printer]) -> Result<Shelf, Refusal> {
    let ports = walk.ports;
    let whose = ports.acquisition.whose(vendor);
    ports.face.announce(&vendor.hosts(), &whose);
    let fetched = || ports.acquisition.package(vendor);
    let package = call(ports, Asked::Package, fetched)?;
    let read = || vendor.offers(&package, printers);
    let offers = call(ports, Asked::Offers, read)?;
    Ok((package, offers))
}
