use crate::call::{call, Asked};
use crate::change::Change;
use crate::offer::Offer;
use crate::plan::Plan;
use crate::preset::Preset;
use crate::refusal::Refusal;
use crate::tick::Tick;
use crate::walk::Walk;

const PLANNING: &str = "reading a ticked filament's preset";

/// The plan the ticks ask for: every ticked filament not installed yet is
/// added, and every installed one that was offered and is not ticked is
/// removed. A preset its vendor refuses is left out and kept with the
/// failures. For each installed preset, one pass over the offers.
pub(crate) fn plan_of(walk: &mut Walk) -> Plan {
    let mut changes = Vec::new();
    for answer in wanted(walk) {
        match answer {
            Ok(preset) => changes.push(Change::Add(preset)),
            Err(refusal) => walk.failed.push((PLANNING.to_string(), refusal)),
        }
    }
    let gone = walk.installed.iter().filter(|name| unticked(walk, name));
    changes.extend(gone.cloned().map(Change::Remove));
    Plan { changes }
}

/// The preset of every tick that names an offer shown and is not installed.
fn wanted(walk: &Walk) -> Vec<Result<Preset, Refusal>> {
    let fresh = walk.ticks.iter().filter(|tick| !held(walk, tick));
    fresh.filter_map(|tick| preset(walk, tick)).collect()
}

/// Whether what a tick asks for is installed already.
fn held(walk: &Walk, tick: &Tick) -> bool {
    let offer = walk.offers.get(tick.offer);
    let is = |offer: &Offer| {
        let mut names = walk.installed.iter();
        names.any(|name| offer.names(name, &tick.nozzle))
    };
    offer.is_some_and(is)
}

/// Asks the offer's own vendor for the preset at the ticked nozzle size.
fn preset(walk: &Walk, tick: &Tick) -> Option<Result<Preset, Refusal>> {
    let owner = *walk.owners.get(tick.offer)?;
    let (vendor, package) = (walk.ports.catalogues[owner], &walk.packages[owner]);
    let asked = || vendor.preset(package, (&walk.offers[tick.offer], &tick.nozzle));
    Some(call(walk.ports, Asked::Preset, asked))
}

/// Whether an installed preset was offered, at any nozzle size, and none of
/// the offers it answers to is ticked.
fn unticked(walk: &Walk, name: &str) -> bool {
    let is = |offer: &Offer| offer.nozzles.iter().any(|size| offer.names(name, size));
    let places = walk.offers.iter().enumerate();
    let its = places.filter(|(_, offer)| is(offer));
    let its: Vec<usize> = its.map(|(place, _)| place).collect();
    let ticked = walk.ticks.iter().any(|tick| its.contains(&tick.offer));
    !its.is_empty() && !ticked
}
