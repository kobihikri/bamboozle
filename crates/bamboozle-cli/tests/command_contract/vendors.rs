//! Both vendors through the one command: the first read from its folder,
//! the second from the package the person downloaded.

use std::io;

use super::{asked, flag, named, said, ADD, FOR, SIZE, WRITTEN, YES};

/// What says whose the files are, and what says a site will be contacted.
const BELONGS: &str = ", and belong to";
const CONTACTS: &str = "I will contact";
/// The file the second vendor's package holds for the machine set up: the
/// machine's folder, the filament, and what kind of file it is.
const HELD: &str = "H2C eSUN PLA-Basic Filament";
const BETWEEN: char = ' ';

/// The second vendor's filament, as the person asks for it.
pub(super) fn second() -> &'static str {
    let (_, rest) = HELD.split_once(BETWEEN).unwrap_or_default();
    let (filament, _) = rest.rsplit_once(BETWEEN).unwrap_or_default();
    filament
}

// contract: CMD-4
#[test]
fn the_command_runs_both_vendors_end_to_end_on_a_studio_folder() -> io::Result<()> {
    let ((_, machine), second) = (named(), second());

    let also = [flag(ADD), second, flag(YES)];
    let (_, ended, after) = asked("both-vendors-end-to-end", &also)?;

    let said = said(&ended);
    let brought = format!("{second} {FOR}{machine}{SIZE}.json");
    let stands = |written: &str| after.iter().any(|(name, _)| name == written);
    assert!(stands(WRITTEN), "the first vendor's is written: {said}");
    assert!(stands(&brought), "the second vendor's is written: {said}");
    assert!(ended.status.success(), "both were added: {said}");
    Ok(())
}

// contract: CMD-18
#[test]
fn no_site_is_said_to_be_contacted_when_packages_are_read_from_a_folder() -> io::Result<()> {
    let (_, ended, _) = asked("no-site-is-said-to-be-contacted", &[])?;

    let said = said(&ended);
    assert!(said.contains(BELONGS), "whose files they are: {said}");
    assert!(!said.contains(CONTACTS), "nobody is contacted: {said}");
    Ok(())
}
