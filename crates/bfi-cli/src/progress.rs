//! What the catalogue command says about its own progress. It is written
//! aside, so that what the command prints as its answer stays the list and
//! the changes made.

use bfi_preset::{Offer, Refusal};

/// The count that takes no plural.
const ONE: usize = 1;
/// What follows "filament" for one, and for any other count.
const ENDINGS: [&str; 2] = ["s", ""];

/// Says the catalogue is being fetched, when the ticks were asked for; a
/// bare list stays the list alone.
pub fn fetching(aloud: bool) {
    if aloud {
        eprintln!("Fetching the filament list...");
    }
}

/// Says how many filaments the catalogue holds for the printers set up.
pub fn found(aloud: bool, offered: &[Offer]) {
    let count: usize = offered.iter().map(|offer| offer.printers.len()).sum();
    let ending = ENDINGS[usize::from(count == ONE)];
    if aloud {
        eprintln!("Found {count} filament{ending} for your printers");
    }
}

/// Says one filament's preset is being fetched.
pub fn downloading(offer: &Offer) {
    eprintln!("Downloading {}...", offer.material);
}

/// Says how many changes were made; the installs stand first among those
/// tried and the removals after them.
pub fn summed(tried: &[Result<(), Refusal>], installs: usize) {
    let done = |part: &[Result<(), Refusal>]| part.iter().filter(|one| one.is_ok()).count();
    let (first, rest) = tried.split_at(installs);
    eprintln!("Done: {} installed, {} removed", done(first), done(rest));
}
