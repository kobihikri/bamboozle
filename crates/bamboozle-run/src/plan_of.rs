use crate::call::{call, Asked};
use crate::change::Change;
use crate::plan::Plan;
use crate::preset::Preset;
use crate::refusal::Refusal;
use crate::tick::Tick;
use crate::walk::Walk;

const PLANNING: &str = "reading a ticked filament's preset";

/// The plan the ticks ask for: every ticked preset not installed yet is
/// added, and every installed preset no longer ticked is removed. A preset
/// its vendor refuses is left out and kept with the failures.
pub(crate) fn plan_of(walk: &mut Walk) -> Plan {
    let asked: Vec<Result<Preset, Refusal>> = wanted(walk);
    let mut presets = Vec::new();
    for answer in asked {
        match answer {
            Ok(preset) => presets.push(preset),
            Err(refusal) => walk.failed.push((PLANNING.to_string(), refusal)),
        }
    }
    let mut changes = removals(walk, &presets);
    let fresh = presets
        .into_iter()
        .filter(|preset| !walk.installed.contains(&preset.name));
    changes.splice(..usize::MIN, fresh.map(Change::Add));
    Plan { changes }
}

/// The preset of every tick that names an offer shown.
fn wanted(walk: &Walk) -> Vec<Result<Preset, Refusal>> {
    walk.ticks
        .iter()
        .filter_map(|tick| preset(walk, tick))
        .collect()
}

/// Asks the offer's own vendor for the preset at the ticked nozzle size.
fn preset(walk: &Walk, tick: &Tick) -> Option<Result<Preset, Refusal>> {
    let owner = *walk.owners.get(tick.offer)?;
    let (vendor, package) = (walk.ports.catalogues[owner], &walk.packages[owner]);
    let asked = || vendor.preset(package, (&walk.offers[tick.offer], &tick.nozzle));
    Some(call(walk.ports, Asked::Preset, asked))
}

/// The installed presets the ticks no longer ask for.
fn removals(walk: &Walk, presets: &[Preset]) -> Vec<Change> {
    let kept = |name: &&String| presets.iter().any(|preset| &preset.name == *name);
    let gone = walk.installed.iter().filter(|name| !kept(name));
    gone.cloned().map(Change::Remove).collect()
}
