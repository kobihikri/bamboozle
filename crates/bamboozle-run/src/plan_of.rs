use crate::change::Change;
use crate::offer::Offer;
use crate::plan::Plan;
use crate::preset::Preset;
use crate::tick::Tick;
use crate::walk::Walk;

/// The plan the ticks ask for: every ticked filament not installed yet is
/// added, by its name alone until its file is had, and every installed one
/// that was offered and is not ticked, or was named, is removed. For each installed
/// preset, one pass over the offers.
pub(crate) fn plan_of(walk: &mut Walk) -> Plan {
    walk.adds = wanted(walk);
    let adds = walk.adds.iter().map(|tick| Change::Add(unread(walk, tick)));
    let gone = walk
        .installed
        .iter()
        .filter(|name| walk.gone.contains(name) || unticked(walk, name));
    let changes = adds.chain(gone.cloned().map(Change::Remove));
    Plan {
        changes: changes.collect(),
    }
}

/// Every tick that names an offer shown and is not installed.
fn wanted(walk: &Walk) -> Vec<Tick> {
    let fresh = |tick: &&Tick| {
        let offer = walk.offers.get(tick.offer);
        offer.is_some_and(|offer| !held(walk, (offer, tick)))
    };
    walk.ticks.iter().filter(fresh).cloned().collect()
}

/// The preset a tick asks for, as it is known before its file is had: the
/// name its vendor says it will carry.
fn unread(walk: &Walk, tick: &Tick) -> Preset {
    let (vendor, _) = &walk.shelves[walk.owners[tick.offer]];
    Preset {
        name: vendor.named((&walk.offers[tick.offer], &tick.nozzle)),
        inherits: String::new(),
        body: String::new(),
    }
}

/// Whether what a tick asks for is installed already.
fn held(walk: &Walk, (offer, tick): (&Offer, &Tick)) -> bool {
    let mut names = walk.installed.iter();
    names.any(|name| offer.names(name, &tick.nozzle))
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
