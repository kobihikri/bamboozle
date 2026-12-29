//! `bamboozle catalogue list` — what a catalogue offers for the printers set
//! up in Studio, shown as a checkbox list with the tool's own installs
//! ticked. The catalogue's source, Studio's settings and the tool's record
//! are each read once, here, and handed to the pure catalogue logic.

use crate::args::{kept_by_this_system, STUDIO_DIR_FLAG};
use bfi_preset::{listed, offers, CatalogueSource, FolderCatalogue, Offer, Refusal};
use bfi_studio::{configured_printers, InstallRecord, CONFIGURATION};
use std::fs;
use std::path::PathBuf;

/// The words that ask for the list.
const VERB: &str = "catalogue";
const LIST: &str = "list";
/// The flag naming a folder that holds a catalogue.
const CATALOGUE_DIR_FLAG: &str = "--catalogue-dir";
/// A flag and its value are two words.
const PAIR_WORDS: usize = 2;
/// Where, under Studio's folder, the tool records what it installed.
const RECORD: &str = "bamboozle/installed.txt";

/// One listing, as the command line asked for it.
pub struct Listing {
    catalogue: PathBuf,
    studio: PathBuf,
}

/// The listing the words ask for, or nothing when they ask for none.
pub fn parse(words: &[&str]) -> Option<Listing> {
    let [VERB, LIST, flags @ ..] = words else {
        return None;
    };
    let catalogue = named(flags, CATALOGUE_DIR_FLAG)?;
    let studio = named(flags, STUDIO_DIR_FLAG).or_else(kept_by_this_system)?;
    Some(Listing { catalogue, studio })
}

/// The folder a flag names among the words after the verb; a flag that
/// stands last, with no value after it, names none.
fn named(flags: &[&str], flag: &str) -> Option<PathBuf> {
    let mut pairs = flags.chunks(PAIR_WORDS);
    let found = pairs.find(|pair| pair.first() == Some(&flag))?;
    let value = found.last().filter(|_| found.len() == PAIR_WORDS);
    value.map(PathBuf::from)
}

/// Prints the list, or says why there is none.
pub fn run(listing: &Listing) -> Result<(), Refusal> {
    let index = FolderCatalogue::in_folder(&listing.catalogue).index()?;
    let settings = fs::read(listing.studio.join(CONFIGURATION)).unwrap_or_default();
    let offered = offers(&index, &configured_printers(&settings));
    let installed = InstallRecord::at(&listing.studio.join(RECORD)).names();
    let names = offered.iter().flat_map(filaments);
    let ticked = names.map(|name| (installed.contains(&name), name));
    let rows: Vec<(String, bool)> = ticked.map(|(ticked, name)| (name, ticked)).collect();
    listed(&rows).iter().for_each(|line| println!("{line}"));
    Ok(())
}

/// The filaments one offer would install: one for each of its printers.
fn filaments(offer: &Offer) -> Vec<String> {
    let printers = offer.printers.iter();
    let named = printers.map(|printer| format!("{} @{printer}", offer.material));
    named.collect()
}
