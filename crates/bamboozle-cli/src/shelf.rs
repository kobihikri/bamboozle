//! A manufacturer's filaments as a page, and one filament's nozzle sizes as
//! the page below it.

use bamboozle_run::{Mark, Offer};
use bamboozle_tui::{Item, Page};

use crate::choice::Choice;
use crate::face_guided::Guided;
use crate::keys::named;
use crate::rooms::{BETWEEN, NOZZLES, SIZE};

const INSTALLED: &str = "installed";
const NOT_INSTALLED: &str = "not installed";
/// The mark of a size, by whether it is ticked.
const TICKS: [Mark; 2] = [Mark::Unticked, Mark::Ticked];
/// What each line of the details names, besides the nozzle sizes.
const PRINTER: &str = "Made for";
const STATUS: &str = "Now";
const MISSING: &str = "Missing";
/// The keys of the filaments and of the sizes, each where it does something.
const KEYS: &str = "space select|enter review|right sizes|/ find|arrows move|esc back|q quit";
/// What stands in place of the filaments when none shows: while adding,
/// while removing, and while something is looked for.
const NONE: &str = "No filament for your printers was found here.";
const NONE_INSTALLED: &str = "Nothing is installed yet. Import filaments, then remove them here.";
const NO_MATCH: &str = "No filament has these letters in its name.";

/// The page where the person is: the filaments listed, or one's sizes.
pub(crate) fn page(face: &Guided, offers: &[Offer], at: (&Choice, &[usize])) -> Page {
    let (choice, listed) = at;
    let under = offers
        .get(choice.at)
        .filter(|_| listed.contains(&choice.at));
    let missing = face.view.borrow().failed.clone();
    let missing = missing
        .into_iter()
        .map(|(_, why)| (MISSING.to_string(), why));
    let told = under.into_iter().flat_map(|offer| told(offer, choice));
    let page = Page {
        path: face.stood.borrow().trail.clone(),
        details: told.chain(missing).collect(),
        status: status(choice),
        keys: keys(choice, under.is_some()),
        ..Page::default()
    };
    match (under, choice.size) {
        (Some(offer), Some(size)) => sizes(page, offer, (choice, size)),
        _ => filaments(page, offers, at),
    }
}

/// The filaments listed, each family above its own.
fn filaments(page: Page, offers: &[Offer], (choice, listed): (&Choice, &[usize])) -> Page {
    let mut rows: Vec<(Option<usize>, Item)> = Vec::new();
    let mut family = None;
    for place in listed {
        let offer = &offers[*place];
        if family.replace(&offer.family) != Some(&offer.family) {
            rows.push((None, heading(&offer.family)));
        }
        let marks = (choice.mark(*place), choice.holds(*place));
        let row = row(offer.material.clone(), marks);
        rows.push((Some(*place), noted(row, offer, (choice, *place))));
    }
    let cursor = rows.iter().position(|(place, _)| *place == Some(choice.at));
    let none = [NONE, NONE_INSTALLED][usize::from(choice.removing)];
    let empty = choice.find.as_ref().map_or(none, |_| NO_MATCH);
    Page {
        items: rows.into_iter().map(|(_, item)| item).collect(),
        cursor: cursor.unwrap_or_default(),
        empty: empty.to_string(),
        ..page
    }
}

/// The nozzle sizes of one filament.
fn sizes(page: Page, offer: &Offer, (choice, cursor): (&Choice, usize)) -> Page {
    let marks = choice.ticked[choice.at].iter().zip(&choice.held[choice.at]);
    let sizes = offer.nozzles.iter().zip(marks);
    let items =
        sizes.map(|(size, (ticked, held))| row(sized(size), (TICKS[usize::from(*ticked)], *held)));
    let mut path = page.path;
    path.push(offer.material.clone());
    Page {
        path,
        items: items.collect(),
        cursor,
        ..page
    }
}

fn heading(family: &str) -> Item {
    Item {
        name: family.to_string(),
        heading: true,
        ..Item::default()
    }
}

/// A row that can be selected, saying whether it is installed.
fn row(name: String, (mark, held): (Mark, bool)) -> Item {
    Item {
        name,
        note: ["", INSTALLED][usize::from(held)].to_string(),
        mark: Some(mark),
        ..Item::default()
    }
}

/// A row says which nozzle sizes the person ticked; while removing, which one
/// it is of.
fn noted(row: Item, offer: &Offer, (choice, place): (&Choice, usize)) -> Item {
    let (held, ticked) = (&choice.held[place], &choice.ticked[place]);
    let sizes = offer.nozzles.iter().zip(ticked);
    let sizes = sizes.filter(|(_, ticked)| choice.removing || **ticked);
    let sizes: Vec<&str> = sizes.map(|(size, _)| size.as_str()).collect();
    let says = choice.removing || held != ticked;
    let note = says.then(|| sized(&sizes.join(BETWEEN)));
    Item {
        note: note.unwrap_or(row.note),
        ..row
    }
}

fn sized(size: &str) -> String {
    format!("{size} {SIZE}")
}

/// What the details say of the filament under the cursor.
fn told(offer: &Offer, choice: &Choice) -> Vec<(String, String)> {
    let held = usize::from(choice.removing || choice.holds(choice.at));
    let lines = [
        ("", offer.material.clone()),
        (PRINTER, offer.printer.clone()),
        (NOZZLES, sized(&offer.nozzles.join(BETWEEN))),
        (STATUS, [NOT_INSTALLED, INSTALLED][held].to_string()),
    ];
    let line = |(name, what): (&str, String)| (name.to_string(), what);
    lines.map(line).to_vec()
}

/// What is looked for, or how many are selected.
fn status(choice: &Choice) -> String {
    let selected = format!("{} selected", choice.selected());
    let find = choice.find.as_ref();
    find.map_or(selected, |typed| format!("find: {typed}"))
}

fn keys(choice: &Choice, stands: bool) -> Vec<String> {
    let above = choice.size.is_none();
    let opens = stands && above && !choice.removing;
    let does = [
        stands,
        choice.meant(stands),
        opens,
        finds(choice, stands),
        stands,
        true,
        true,
    ];
    named(KEYS, &does)
}

/// Whether there is anything to find, or a find to change.
fn finds(choice: &Choice, stands: bool) -> bool {
    choice.size.is_none() && (stands || choice.find.is_some())
}
