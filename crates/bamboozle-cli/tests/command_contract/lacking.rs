//! A printer Studio is not set up with: CMD-24 and CMD-25.
#![cfg(unix)]

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::screen::{asking, in_terminal, typed, ONCE, WHOLE_RUN};
use super::{files, flag, named, program, said, scratch, ADDITION, WRITTEN};
use super::{ADD, INDEX, PLAIN};

/// The printer Studio ships a profile for and is not set up with.
const LACKED: &str = "Bambu Lab Suite";
const SET: &str = "system/BBL.json";
const PROFILE: &str = "system/BBL/suite.json";
/// What the set of profiles opens with, and the same with that printer in it.
const OPENS: &str = r#""filament_list":"#;
const LISTED: &str =
    r#""machine_model_list":[{"name":"Bambu Lab Suite","sub_path":"suite.json"}],"filament_list":"#;
const SIZED: &str = r#"{"nozzle_diameter":"0.4"}"#;
/// Down to Printers and in, onto the second printer, Space, and leave.
const CHOOSE: &str = "\u{1b}[B\r\u{1b}[B q";
/// The same, but back, up to Filaments, in to the first manufacturer, the
/// filament ticked under each printer, reviewed and approved.
const INSTALL: &str = "\u{1b}[B\r\u{1b}[B \u{1b}[D\u{1b}[A\r\r\r \u{1b}[B \r\rq";
const PRINTER: usize = 3;
/// How many of the words name the program.
const ITS_NAME: usize = 1;
const CHOICE: &str = "printers.txt";
/// Where the printers of an offer begin, and where one of them ends.
const PRINTERS: char = '[';
const ENDS: char = '}';
const AND: &str = "},";

/// Lays out a Studio that ships the other printer, a vendor that publishes
/// for both, and the words that name their folders.
fn laid(case: &str) -> io::Result<(PathBuf, Vec<OsString>)> {
    let (studio, words) = asking(&scratch(case)?)?;
    ships(&studio).and(both(&words))?;
    Ok((studio, words))
}

/// Has Studio ship the profile of the other printer.
fn ships(studio: &Path) -> io::Result<()> {
    let set = fs::read_to_string(studio.join(SET))?;
    let listed = fs::write(studio.join(SET), set.replace(OPENS, LISTED));
    listed.and(fs::write(studio.join(PROFILE), SIZED))
}

/// Has the vendor, whose folder is the last word, publish for both printers.
fn both(words: &[OsString]) -> io::Result<()> {
    let vendor = words.last().map(Path::new).unwrap_or(Path::new(INDEX));
    let index = vendor.join(INDEX).with_extension("json");
    let listed = fs::read_to_string(&index)?;
    let (_, printers) = listed.rsplit_once(PRINTERS).unwrap_or_default();
    let (one, _) = printers.split_once(ENDS).unwrap_or_default();
    let all = [one, &lacked(one)].join(AND);
    fs::write(&index, listed.replace(one, &all))
}

/// What a text says with the other printer in place of the one set up.
fn lacked(text: &str) -> String {
    let (_, machine) = named();
    text.replace(machine, LACKED)
}

/// Which of the two printers a plain run would add the filament for: the one
/// set up, then the other.
fn added(words: &[OsString], more: &[&str]) -> io::Result<Vec<bool>> {
    let mut command = program();
    command.args(words.iter().skip(ITS_NAME)).arg(flag(PLAIN));
    let ended = command.args([flag(ADD), named().0]).args(more).output()?;
    let said = said(&ended);
    let both = [ADDITION.to_string(), lacked(ADDITION)];
    Ok(both.iter().map(|one| said.contains(one)).collect())
}

/// Types these keys on the screen over the folders of this case.
fn chose(case: &str, keys: &str) -> io::Result<(PathBuf, Vec<OsString>, String)> {
    let (studio, words) = laid(case)?;
    let (ended, drew) = typed(in_terminal(WHOLE_RUN, &words), ONCE, keys)?;
    assert!(ended, "ended well: {drew}");
    Ok((studio, words, drew))
}

// contract: CMD-24
#[test]
fn a_printer_studio_lacks_is_chosen_on_the_screen() -> io::Result<()> {
    let (studio, _, drew) = chose("a-printer-studio-lacks-chosen", INSTALL)?;

    let written = files(&studio);
    let stands = |part: String| written.iter().any(|(name, _)| name.contains(&part));
    let parts = [WRITTEN.to_string(), lacked(WRITTEN), CHOICE.to_string()];
    assert_eq!(parts.map(stands), [true, true, false], "for both: {drew}");
    Ok(())
}

// contract: CMD-24
#[test]
fn a_printer_studio_lacks_stays_chosen() -> io::Result<()> {
    let (_, words, _) = chose("a-printer-studio-lacks-stays", CHOOSE)?;

    assert_eq!(added(&words, &[])?, [true, true]);
    Ok(())
}

// contract: CMD-25
#[test]
fn a_printer_studio_lacks_is_named_by_a_flag() -> io::Result<()> {
    let (_, words) = laid("a-printer-studio-lacks-named")?;

    let named = added(&words, &[flag(PRINTER), LACKED])?;
    let after = added(&words, &[])?;

    assert_eq!([named, after], [[false, true], [true, false]]);
    Ok(())
}
