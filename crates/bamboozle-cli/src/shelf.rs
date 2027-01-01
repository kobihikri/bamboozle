//! A manufacturer's filaments as a page, and one filament's nozzle sizes as
//! the page below it.

use std::iter;

use bamboozle_run::{Mark, Offer};
use bamboozle_tui::{Item, Page};

use crate::choice::Choice;
use crate::face_guided::Guided;
use crate::headed::headed;
use crate::keys::named;
use crate::rooms::{BETWEEN, SIZE, TICKS};
use crate::shelved::{size, Shelved};

const ONE: usize = 1;
const INSTALLED: &str = "installed";
const NOT_INSTALLED: &str = "not installed";
/// What a row calls the sizes it counts.
const SIZES: &str = "sizes";
/// What each line of the details names.
const PRINTER: &str = "Made for";
const STATUS: &str = "Now";
const MISSING: &str = "Missing";
/// What is said of sizes the manufacturer did not publish: on a row, and
/// before and after the sizes in the details.
const ADAPTED: &str = "adapted";
const NOT_PUBLISHED: &str = "Adapted";
const WHO: &str = "bamboozle adapted these from the manufacturer's nearest size";
/// The keys of the filaments and of the sizes, each where it does something.
const KEYS: &str = "space select|enter review|right sizes|/ find|arrows move|esc back|q quit";
/// What stands in place of the filaments when none shows: while adding,
/// while removing, and while something is looked for.
const NONE: &str =
    "No filament for the printers selected was found here. Printers, on Home, lists them.";
const NONE_INSTALLED: &str = "Nothing is installed yet. Import filaments, then remove them here.";
const NO_MATCH: &str = "No filament has these letters in its name.";

/// The page where the person is: the filaments listed, or one's sizes.
pub(crate) fn page(face: &Guided, shelf: &[Shelved], at: (&Choice, &[usize])) -> Page {
    let (choice, listed) = at;
    let under = shelf.get(choice.at).filter(|_| listed.contains(&choice.at));
    let missing = face.view.borrow().failed.clone();
    let missing = missing
        .into_iter()
        .map(|(_, why)| (MISSING.to_string(), why));
    let told = under.into_iter().flat_map(|one| told(one, choice));
    let page = Page {
        path: face.stood.borrow().trail.clone(),
        details: told.chain(missing).collect(),
        status: status(choice),
        keys: keys(choice, under.is_some()),
        ..Page::default()
    };
    match (under, choice.size) {
        (Some(one), Some(size)) => sizes(page, one, (choice, size)),
        _ => filaments(page, shelf, at),
    }
}

/// The filaments listed, each family above its own.
fn filaments(page: Page, shelf: &[Shelved], (choice, listed): (&Choice, &[usize])) -> Page {
    let row = |place: &usize| {
        let one = &shelf[*place];
        let marks = (choice.mark(*place), choice.holds(*place));
        let row = row(one.material.clone(), marks);
        (one.family.as_str(), noted(row, one, (choice, *place)))
    };
    let at = listed.iter().position(|place| *place == choice.at);
    let (items, cursor) = headed(listed.iter().map(row), at.unwrap_or_default());
    let none = [NONE, NONE_INSTALLED][usize::from(choice.removing)];
    let empty = choice.find.as_ref().map_or(none, |_| NO_MATCH);
    Page {
        items,
        cursor,
        empty: empty.to_string(),
        ..page
    }
}

/// The nozzle sizes of one filament, each printer above its own where there
/// are several.
fn sizes(page: Page, one: &Shelved, (choice, at): (&Choice, usize)) -> Page {
    let marks = choice.ticked[choice.at].iter().zip(&choice.held[choice.at]);
    let several = one.printers().len() > ONE;
    let rows = one.slots.iter().zip(marks);
    let rows = rows.map(|((_, offer), (ticked, held))| {
        let marks = (TICKS[usize::from(*ticked)], *held);
        let above = ["", offer.printer.as_str()][usize::from(several)];
        (above, told_of(row(sized(size(offer)), marks), offer))
    });
    let (items, cursor) = headed(rows, at);
    let mut path = page.path;
    path.push(one.material.clone());
    Page {
        path,
        items,
        cursor,
        ..page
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
/// it is of; and where it has nothing else to say, what sizes there are.
fn noted(row: Item, one: &Shelved, (choice, place): (&Choice, usize)) -> Item {
    let (held, ticked) = (&choice.held[place], &choice.ticked[place]);
    let sizes = one.sizes(|slot| choice.removing || ticked[slot]);
    let says = choice.removing || held != ticked;
    let silent = row.note.is_empty().then(|| counted(one));
    let note = says.then(|| sized(&sizes)).or(silent);
    Item {
        note: note.unwrap_or(row.note),
        ..row
    }
}

/// How many nozzle sizes a filament can be had in, or the one it can.
fn counted(one: &Shelved) -> String {
    let sizes = one.sizes(|_| true);
    let many = sizes.split(BETWEEN).count();
    match many > ONE {
        true => format!("{many} {SIZES}"),
        false => sized(&sizes),
    }
}

/// A size's row says whether it was adapted, besides what it says already.
fn told_of(row: Item, offer: &Offer) -> Item {
    let adapted = (!offer.adapted.is_empty()).then(|| ADAPTED.to_string());
    let says = adapted.into_iter().chain(Some(row.note));
    let says: Vec<String> = says.filter(|one| !one.is_empty()).collect();
    Item {
        note: says.join(BETWEEN),
        ..row
    }
}

fn sized(size: &str) -> String {
    format!("{size} {SIZE}")
}

/// What the details say of the filament under the cursor.
fn told(one: &Shelved, choice: &Choice) -> Vec<(String, String)> {
    let held = usize::from(choice.removing || choice.holds(choice.at));
    let printers = one.printers().into_iter().map(|printer| {
        let sizes = one.sizes(|slot| one.slots[slot].1.printer == printer);
        (PRINTER, format!("{printer}: {}", sized(&sizes)))
    });
    let named = iter::once(("", one.material.clone()));
    let stands = iter::once((STATUS, [NOT_INSTALLED, INSTALLED][held].to_string()));
    let sizes = one.sizes(|slot| !one.slots[slot].1.adapted.is_empty());
    let adapted = (!sizes.is_empty()).then(|| (NOT_PUBLISHED, format!("{}: {WHO}", sized(&sizes))));
    let lines = named.chain(printers).chain(stands).chain(adapted);
    lines.map(|(name, what)| (name.to_string(), what)).collect()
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
