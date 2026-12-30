//! `bamboozle catalogue list` and `catalogue choose` — what a catalogue
//! offers for the printers set up in Studio, shown as a checkbox list with
//! the tool's own installs ticked; `choose` then takes the row numbers typed
//! and has the ticks carried out. The catalogue's source, Studio's settings
//! and the tool's record are each read once, here, and handed to the pure
//! catalogue logic.

use crate::args::{kept_by_this_system, STUDIO_DIR_FLAG};
use bamboozle_catalogue::SiteCatalogue;
use bamboozle_preset::{chosen, listed, offers, screen_rows, toggled};
use bamboozle_preset::{CatalogueSource, FolderCatalogue, Offer, Refusal};
use bamboozle_studio::{configured_printers, InstallRecord, CONFIGURATION};
use catalogue_apply::{carried_out, progress};
use std::fs;
use std::io;
use std::path::PathBuf;

#[path = "catalogue_apply.rs"]
pub mod catalogue_apply;
#[path = "terminal.rs"]
mod terminal;

/// What a refusal names when the checkbox screen could not be shown.
const SCREEN: &str = "the checkbox screen";

/// The words that ask for the list, and for the list with its ticks taken.
const VERB: &str = "catalogue";
const LIST: &str = "list";
const CHOOSE: &str = "choose";
/// The flag naming a folder that holds a catalogue.
const CATALOGUE_DIR_FLAG: &str = "--catalogue-dir";
/// The flag naming a site that serves a catalogue, and the site read when
/// neither a folder nor a site is named: the vendor's own.
const CATALOGUE_URL_FLAG: &str = "--catalogue-url";
pub const VENDOR_SITE: &str = "https://presets.polymaker.com";
/// A flag and its value are two words.
const PAIR_WORDS: usize = 2;
/// Where, under Studio's folder, the tool records what it installed.
pub const RECORD: &str = "bamboozle/installed.txt";
/// What a user is told before the first line is read.
const PROMPT: &str = "type row numbers to tick or untick, then an empty line to apply";

/// Why a list has no row.
const NO_PRINTER: &str = "no printer is set up in this Bambu Studio folder, so nothing is offered; add a printer in Bambu Studio first";
const NO_OFFER: &str = "the catalogue offers nothing for the printers set up in Bambu Studio";

/// One listing, as the command line asked for it.
pub struct Listing {
    source: Box<dyn CatalogueSource>,
    studio: PathBuf,
    choose: bool,
}

/// The listing the words ask for, or nothing when they ask for none.
pub fn parse(words: &[&str]) -> Option<Listing> {
    let (act, flags) = asked(words)?;
    let source = sourced(flags);
    let studio = named(flags, STUDIO_DIR_FLAG).or_else(kept_by_this_system)?;
    let choose = act == CHOOSE;
    Some(Listing {
        source,
        studio,
        choose,
    })
}

/// The act asked for and the flags after it: the verb named, or with no
/// verb at all the list with its ticks taken.
fn asked<'a>(words: &'a [&'a str]) -> Option<(&'a str, &'a [&'a str])> {
    let bare = flags_alone(words);
    match words {
        [VERB, act @ (LIST | CHOOSE), flags @ ..] => Some((*act, flags)),
        flags if bare => Some((CHOOSE, flags)),
        _ => None,
    }
}

/// Whether the words are this command's own flags alone, each with its
/// value; no word at all is that too.
fn flags_alone(words: &[&str]) -> bool {
    let own = [CATALOGUE_DIR_FLAG, CATALOGUE_URL_FLAG, STUDIO_DIR_FLAG];
    let mut pairs = words.chunks(PAIR_WORDS);
    pairs.all(|pair| own.contains(&pair[usize::MIN]) && pair.len() == PAIR_WORDS)
}

/// The catalogue the words name: the folder named, or else the site named,
/// or else the vendor's own site.
fn sourced(flags: &[&str]) -> Box<dyn CatalogueSource> {
    let stated = named(flags, CATALOGUE_URL_FLAG);
    let url = stated.map(|url| url.to_string_lossy().into_owned());
    let site = SiteCatalogue::at(url.as_deref().unwrap_or(VENDOR_SITE));
    let folder = named(flags, CATALOGUE_DIR_FLAG).map(|dir| FolderCatalogue::in_folder(&dir));
    match folder {
        Some(folder) => Box::new(folder),
        None => Box::new(site),
    }
}

/// The folder a flag names among the words after the verb; a flag that
/// stands last, with no value after it, names none.
fn named(flags: &[&str], flag: &str) -> Option<PathBuf> {
    let mut pairs = flags.chunks(PAIR_WORDS);
    let found = pairs.find(|pair| pair.first() == Some(&flag))?;
    let value = found.last().filter(|_| found.len() == PAIR_WORDS);
    value.map(PathBuf::from)
}

/// Prints the list and, when the ticks were asked for, takes them and has
/// them carried out; or says why not.
pub fn run(listing: &Listing) -> Result<(), Refusal> {
    let source = listing.source.as_ref();
    let settings = fs::read(listing.studio.join(CONFIGURATION)).unwrap_or_default();
    let printers = configured_printers(&settings);
    progress::fetching(listing.choose);
    let offered = offers(&source.index()?, &printers);
    progress::found(listing.choose, &offered);
    explained(offered.len(), printers.len());
    let installed = InstallRecord::at(&listing.studio.join(RECORD)).names();
    let ticked = settled(listing.choose, &offered, &installed)?;
    ticked.map_or(Ok(()), |ticked| {
        carried_out(&listing.studio, source, &ticked)
    })
}

/// The filaments left chosen, or nothing when no change was asked for: on
/// the checkbox screen where there is a terminal and something to show,
/// else through the printed list and the lines typed.
fn settled(
    choose: bool,
    offered: &[Offer],
    installed: &[String],
) -> Result<Option<Vec<(String, Offer)>>, Refusal> {
    let owed = [choose, !offered.is_empty(), terminal::interactive()];
    if owed.contains(&false) {
        return Ok(in_lines(choose, offered, installed));
    }
    let left = terminal::picked(screen_rows(offered, installed));
    let rows = left.map_err(|error| Refusal::of(SCREEN, &error.to_string()))?;
    Ok(rows.map(chosen))
}

/// The list printed and, when the ticks were asked for, the filaments left
/// ticked once the lines typed have toggled them.
fn in_lines(choose: bool, offered: &[Offer], installed: &[String]) -> Option<Vec<(String, Offer)>> {
    let rows: Vec<(String, Offer)> = offered.iter().flat_map(filaments).collect();
    let standing = rows.iter().map(|(name, _)| installed.contains(name));
    let ticks: Vec<bool> = standing.collect();
    shown(&rows, &ticks);
    let settled = choose.then(|| typed(&rows, ticks))?;
    let kept = rows.into_iter().zip(settled).filter(|(_, tick)| *tick);
    Some(kept.map(|(row, _)| row).collect())
}

/// Says aside why no row is listed, when none is: no printer is set up, or
/// the catalogue has nothing for those that are.
fn explained(rows: usize, printers: usize) {
    let causes = [NO_OFFER, NO_PRINTER];
    let cause = causes[usize::from(printers == usize::MIN)];
    if rows == usize::MIN {
        eprintln!("{cause}");
    }
}

/// The rows printed as the checkbox list.
fn shown(rows: &[(String, Offer)], ticks: &[bool]) {
    let boxed = rows.iter().zip(ticks);
    let named: Vec<(String, bool)> = boxed
        .map(|((name, _), tick)| (name.clone(), *tick))
        .collect();
    listed(&named).iter().for_each(|line| println!("{line}"));
}

/// The ticks once the lines typed have toggled them: every line
/// up to the first empty one, or the end of what is typed, the list shown
/// again after each.
fn typed(rows: &[(String, Offer)], ticks: Vec<bool>) -> Vec<bool> {
    println!("{PROMPT}");
    let lines = io::stdin().lines().map_while(Result::ok);
    let asked = lines.take_while(|line| !line.trim().is_empty());
    asked.fold(ticks, |ticks, line| {
        let next = toggled(&ticks, &line);
        shown(rows, &next);
        next
    })
}

/// The filaments one offer would install: one for each of its printers, each
/// beside the offer narrowed to that printer.
fn filaments(offer: &Offer) -> Vec<(String, Offer)> {
    let one = |printer: &String| Offer {
        material: offer.material.clone(),
        path: offer.path.clone(),
        printers: vec![printer.clone()],
    };
    let printers = offer.printers.iter();
    let named = printers.map(|printer| (format!("{} @{printer}", offer.material), one(printer)));
    named.collect()
}
