//! What Printers and History hold, and what the first row of a page says.

use bamboozle_run::{Mark, PastRun, Printer};

use crate::ago::ago;
use crate::known::Known;
use crate::place::Place;

/// What Studio is, by whether it runs, and when none was found.
const STUDIO: [&str; 2] = ["Studio closed", "Studio open"];
const NOT_FOUND: &str = "Studio not found";
const NO_STUDIO: &str = "Bambu Studio was not found. Open it once, then come back here.";
const NO_PRINTER: &str =
    "No printer is set up in Bambu Studio. Add one there, then come back here.";
const NO_RUN: &str = "Nothing was changed yet. What you add and remove will be listed here.";
/// What stands before each thing a run did, and the words of its row.
const DID: [&str; 3] = ["Added", "Removed", "Failed"];
/// The mark of what can be ticked, by whether it is.
pub(crate) const TICKS: [Mark; 2] = [Mark::Unticked, Mark::Ticked];
/// What is said of a printer Studio is set up with, and of any other.
const SET_UP: &str = "in Studio";
const TO_ADD: &str =
    "Not set up in Bambu Studio. Filaments for it are listed there once you add this printer.";
/// How many printers the first row names, and what it calls more of them.
const FEW: usize = 3;
const PRINTERS: &str = "printers";
pub(crate) const SIZE: &str = "mm";
pub(crate) const NOZZLES: &str = "Nozzle sizes";
pub(crate) const BETWEEN: &str = ", ";

/// What is known of Studio and the printer, in one line.
pub(crate) fn context(known: &Known, between: &str) -> String {
    let studio = known.studio.map(|runs| STUDIO[usize::from(runs)]);
    let printers = known.printers.iter().map(|printer| printer.name.clone());
    let many = format!("{} {PRINTERS}", known.printers.len());
    let printers = match known.printers.len() > FEW {
        true => vec![many],
        false => printers.collect(),
    };
    let all = [studio.unwrap_or(NOT_FOUND).to_string()];
    let all: Vec<String> = all.into_iter().chain(printers).collect();
    all.join(&format!(" {between} "))
}

/// Every printer, each with its nozzle sizes and whether it is chosen.
pub(crate) fn printers(known: &Known) -> (Vec<Place>, String) {
    let empty = [NO_STUDIO, NO_PRINTER][usize::from(known.studio.is_some())];
    let places = known.every.iter().map(|one| printer(one, known));
    (places.collect(), empty.to_string())
}

fn printer(printer: &Printer, known: &Known) -> Place {
    let sizes = format!("{} {SIZE}", printer.nozzles.join(BETWEEN));
    let chosen = known.printers.iter().any(|one| one.name == printer.name);
    let set_up = known.set_up.contains(&printer.name);
    let to_add = (!set_up).then(|| (String::new(), TO_ADD.to_string()));
    let sizes = [(NOZZLES.to_string(), sizes)];
    Place {
        name: printer.name.clone(),
        note: ["", SET_UP][usize::from(set_up)].to_string(),
        told: sizes.into_iter().chain(to_add).collect(),
        mark: Some(TICKS[usize::from(chosen)]),
        ..Place::default()
    }
}

/// The runs that changed something, each with what it did.
pub(crate) fn history(known: &Known) -> (Vec<Place>, String) {
    let places = known.runs.iter().map(|run| past(run, known.now));
    (places.collect(), NO_RUN.to_string())
}

fn past(run: &PastRun, now: u64) -> Place {
    let did = DID.iter().zip([&run.added, &run.removed, &run.failed]);
    let did: Vec<(&&str, &Vec<String>)> = did.filter(|(_, what)| !what.is_empty()).collect();
    let counts = did.iter().map(|(name, what)| {
        let name = name.to_lowercase();
        format!("{} {name}", what.len())
    });
    let told = did.iter().flat_map(|(name, what)| listed(name, what));
    Place {
        name: ago(now, run.begun),
        note: counts.collect::<Vec<String>>().join(BETWEEN),
        told: told.collect(),
        ..Place::default()
    }
}

/// These under one name, which stands before the first alone.
fn listed(name: &str, what: &[String]) -> Vec<(String, String)> {
    let line = |(place, one): (usize, &String)| {
        let name = [name, " "][usize::from(place > usize::MIN)];
        (name.to_string(), one.clone())
    };
    what.iter().enumerate().map(line).collect()
}
