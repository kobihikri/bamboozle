use crate::call::{call, Asked};
use crate::event::Event;
use crate::offer::Offer;
use crate::package::Package;
use crate::port_catalogue::Catalogue;
use crate::ports::Ports;
use crate::printer::Printer;
use crate::refusal::Refusal;
use crate::studio::Studio;
use crate::walk::Walk;

/// A vendor and the package had of it.
pub(crate) type Shelf<'a> = (&'a dyn Catalogue, Package);

const LOOKING: &str = "looking for Studio and the vendors' filaments";

/// Looking: finds Studio, its printers, each vendor's offers and what this
/// tool installed; a port that refuses fails the look with its reason, but
/// for a missing package while another vendor's is there.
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
    let ports = walk.ports;
    let (studio, printers) = studio(ports)?;
    let chosen = walk.asked.iter().filter_map(|at| ports.catalogues.get(*at));
    let chosen: Vec<&dyn Catalogue> = chosen.copied().collect();
    let (shelves, offered) = vendors(ports, (&chosen, &printers))?;
    let asked = || ports.recorder.installed(&studio);
    walk.installed = call(ports, Asked::Installed, asked)?;
    walk.shelves = shelves;
    walk.studio = studio;
    stock(walk, offered);
    Ok(())
}

/// Keeps each vendor's offers, every offer with the place of its vendor's
/// shelf; what an earlier look kept is dropped first.
fn stock(walk: &mut Walk, offered: Vec<Vec<Offer>>) {
    walk.offers.clear();
    walk.owners.clear();
    for (shelf, offers) in offered.into_iter().enumerate() {
        walk.owners.extend(offers.iter().map(|_| shelf));
        walk.offers.extend(offers);
    }
}

fn studio(ports: &Ports) -> Result<(Studio, Vec<Printer>), Refusal> {
    let studio = call(ports, Asked::Find, || ports.locator.find())?;
    let asked = || ports.locator.printers(&studio);
    let printers = call(ports, Asked::Printers, asked)?;
    Ok((studio, printers))
}

/// The shelf of each vendor chosen, and what each of them offers for these
/// printers, given as `(chosen, printers)`.
fn vendors<'a>(
    ports: &Ports<'a>,
    wanted: (&[&'a dyn Catalogue], &[Printer]),
) -> Result<(Vec<Shelf<'a>>, Vec<Vec<Offer>>), Refusal> {
    let (chosen, printers) = wanted;
    let shelves = shelves(ports, chosen)?;
    let offered = shelves.iter().map(|shelf| offered(ports, shelf, printers));
    let offered: Result<Vec<Vec<Offer>>, Refusal> = offered.collect();
    offered.map(|offered| (shelves, offered))
}

/// Every chosen vendor whose package can be had, with it. The others are passed
/// over, unless none can be had: then the first one's reason.
fn shelves<'a>(ports: &Ports, chosen: &[&'a dyn Catalogue]) -> Result<Vec<Shelf<'a>>, Refusal> {
    let asked = chosen.iter().map(|vendor| package(ports, *vendor));
    let (had, missing): (Vec<_>, Vec<_>) = asked.partition(Result::is_ok);
    let why = missing.into_iter().find_map(Result::err);
    let why = why.filter(|_| had.is_empty());
    why.map_or_else(|| had.into_iter().collect(), Err)
}

/// Says whose files a vendor's are and where they come from, and only then
/// asks for them.
fn package<'a>(ports: &Ports, vendor: &'a dyn Catalogue) -> Result<Shelf<'a>, Refusal> {
    let whose = ports.acquisition.whose(vendor);
    let contacted = ports.acquisition.contacts(vendor);
    ports.face.announce(&contacted, &whose);
    let fetched = || ports.acquisition.package(vendor);
    let package = call(ports, Asked::Package, fetched)?;
    Ok((vendor, package))
}

/// What a vendor offers for these printers.
fn offered(ports: &Ports, shelf: &Shelf, printers: &[Printer]) -> Result<Vec<Offer>, Refusal> {
    let (vendor, package) = shelf;
    call(ports, Asked::Offers, || vendor.offers(package, printers))
}
