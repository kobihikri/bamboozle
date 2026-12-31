//! What Printers and History hold, and what the first row of a page says.

use bamboozle_run::{PastRun, Printer};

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
pub(crate) const SIZE: &str = "mm";
pub(crate) const NOZZLES: &str = "Nozzle sizes";
pub(crate) const BETWEEN: &str = ", ";

/// What is known of Studio and the printer, in one line.
pub(crate) fn context(known: &Known, between: &str) -> String {
    let studio = known.studio.map(|runs| STUDIO[usize::from(runs)]);
    let printers = known.printers.iter().map(|printer| printer.name.as_str());
    let all = [studio.unwrap_or(NOT_FOUND)].into_iter().chain(printers);
    all.collect::<Vec<&str>>().join(&format!(" {between} "))
}

/// The printers, each with its nozzle sizes.
pub(crate) fn printers(known: &Known) -> (Vec<Place>, String) {
    let empty = [NO_STUDIO, NO_PRINTER][usize::from(known.studio.is_some())];
    let places = known.printers.iter().map(printer);
    (places.collect(), empty.to_string())
}

fn printer(printer: &Printer) -> Place {
    let sizes = format!("{} {SIZE}", printer.nozzles.join(BETWEEN));
    Place {
        name: printer.name.clone(),
        told: vec![(NOZZLES.to_string(), sizes)],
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
