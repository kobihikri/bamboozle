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
const PRINTERS: [&str; 2] = [
    "Printers",
    "Every Bambu Lab printer. Filaments are offered for those you select.",
];
const HISTORY: [&str; 2] = ["History", "What bamboozle did before, run by run."];
/// How a manufacturer's files arrive: the word on its row, and the sentence.
const FETCHED: [&str; 2] = [
    "fetched",
    "bamboozle gets the files from the manufacturer's site.",
];
const BRING: [&str; 2] = [
    "your download",
    "The manufacturer's own file, which you downloaded. It is kept, and a newer one in that folder is taken instead.",
];
/// What the details call who published the files when it was not the
/// manufacturer, and what such files are.
const FROM: &str = "From";
const GATHERED: &str = "bamboozle gets the files by itself. They are not the maker's own tuned profiles: they set its temperatures on Bambu Studio's generic presets. Download the maker's own file and it is used instead.";
/// What the details call the file, its page and its folder.
const CALLED: [&str; 3] = ["File", "Page", "Folder"];

/// Home, holding every place there is for these manufacturers and what is
/// known.
pub(crate) fn home(makers: &[Maker], known: &Known) -> Place {
    let import = makers.iter().enumerate();
    let import = import.map(|maker| manufacturer(maker, known)).collect();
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
fn manufacturer((at, maker): (usize, &Maker), known: &Known) -> Place {
    let [note, means] = [FETCHED, BRING][usize::from(maker.brought.is_some())];
    let mut gathered = known.gathered.iter();
    let gathered = gathered.find(|(name, _)| *name == maker.name);
    let means = gathered.map_or(means, |_| GATHERED);
    let mut place = Place::named(&maker.name, means);
    let from = gathered.map(|(_, who)| (FROM.to_string(), who.clone()));
    let file = maker.brought.iter().flat_map(asked_for).chain(from);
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
