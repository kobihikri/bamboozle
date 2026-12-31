//! The places of the system, from Home down to the manufacturers.

use bamboozle_run::{Brought, Maker};

use crate::errand::Errand;
use crate::known::Known;
use crate::place::Place;
use crate::rooms::{history, printers};

/// A place's name and the sentence about it.
const WORDS: usize = 2;
const HOME: &str = "Home";
const FILAMENTS: [&str; 2] = [
    "Filaments",
    "Import profiles from their manufacturers, and manage the ones already installed.",
];
const IMPORT: [&str; 2] = [
    "Import",
    "Choose a manufacturer, then its filaments and nozzle sizes.",
];
const INSTALLED: [&str; 2] = [
    "Installed",
    "The filaments bamboozle added to Bambu Studio. Remove them here.",
];
const PRINTERS: [&str; 2] = ["Printers", "Your printers in Bambu Studio."];
const HISTORY: [&str; 2] = ["History", "What bamboozle did before, run by run."];
/// How a manufacturer's files arrive: the word on its row, and the sentence.
const FETCHED: [&str; 2] = [
    "fetched",
    "bamboozle gets the files from the manufacturer's site.",
];
const BRING: [&str; 2] = [
    "your download",
    "Enter opens that page. Download the file there: it is taken as soon as it is in that folder, and kept.",
];
/// What the details call the file, its page and its folder.
const CALLED: [&str; 3] = ["File", "Page", "Folder"];

/// Home, holding every place there is for these manufacturers and what is
/// known.
pub(crate) fn home(makers: &[Maker], known: &Known) -> Place {
    let import = makers.iter().enumerate().map(manufacturer).collect();
    let nobody = Errand {
        makers: Vec::new(),
        removing: true,
    };
    let installed = Place {
        errand: Some(nobody),
        note: known.installed.len().to_string(),
        ..place(INSTALLED)
    };
    let filaments = vec![place(IMPORT).holding(import), installed];
    let areas = vec![
        place(FILAMENTS).holding(filaments),
        room(PRINTERS, printers(known)),
        room(HISTORY, history(known)),
    ];
    Place::named(HOME, "").holding(areas)
}

fn place([name, means]: [&str; WORDS]) -> Place {
    Place::named(name, means)
}

/// A place that holds these, or says what would fill it.
fn room(words: [&str; WORDS], (holds, empty): (Vec<Place>, String)) -> Place {
    Place {
        empty,
        ..place(words).holding(holds)
    }
}

/// A manufacturer: how its files arrive, and which one a person brings.
fn manufacturer((at, maker): (usize, &Maker)) -> Place {
    let [note, means] = [FETCHED, BRING][usize::from(maker.brought.is_some())];
    let mut place = Place::named(&maker.name, means);
    let file = maker.brought.iter().flat_map(asked_for);
    place.told.splice(usize::MIN..usize::MIN, file);
    Place {
        note: note.to_string(),
        errand: Some(Errand {
            makers: vec![at],
            removing: false,
        }),
        ..place
    }
}

/// The file a person brings, its page and its folder, each by its name.
fn asked_for(brought: &Brought) -> Vec<(String, String)> {
    let what = [&brought.file, &brought.page, &brought.folder];
    let named = CALLED.iter().zip(what);
    named
        .map(|(name, what)| (name.to_string(), what.clone()))
        .collect()
}
