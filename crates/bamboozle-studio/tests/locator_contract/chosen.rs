//! The printers a person chose: LOC-14 to LOC-17, held against the chosen
//! printers over an installed Studio that is set up with one of three.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use bamboozle_run::{Printer, Studio, StudioLocator};
use bamboozle_studio::{ChosenPrinters, InstalledStudio, CONFIGURATION};

use super::scratch::scratch;

const SETTINGS: &str = r#"{"models":[{"model":"Maker Set Up","nozzle_diameter":"0.45"}]}"#;
/// The set of profiles Studio ships: the printer set up, two it is not set
/// up with, one whose profile names no size and one without a profile.
const PROFILES: &str = r#"{"machine_model_list":[
    {"name":"Maker Set Up","sub_path":"machine/up.json"},
    {"name":"Maker Other","sub_path":"machine/other.json"},
    {"name":"Maker Third","sub_path":"machine/third.json"},
    {"name":"Maker Sizeless","sub_path":"machine/sizeless.json"},
    {"name":"Maker Lost","sub_path":"machine/lost.json"}]}"#;
const MODELS: [(&str, &str); 4] = [
    ("up", r#"{"nozzle_diameter":"0.45;0.25"}"#),
    ("other", r#"{"nozzle_diameter":"0.45;0.25;0.65"}"#),
    ("third", r#"{"nozzle_diameter":"0.45"}"#),
    ("sizeless", "{}"),
];
const UP: &str = "Maker Set Up";
const OTHER: &str = "Maker Other";
const THIRD: &str = "Maker Third";
const SHIPPED: &str = "shipped";
const SET: &str = "shipped/BBL.json";
const MACHINES: &str = "BBL/machine";
/// The sizes of every printer, as they are to be answered.
const SIZES: &str = "0.45|0.25 0.45 0.65|0.45";
const KEPT: &str = "kept/printers.txt";

/// Lays out Studio's folder, its profiles and a place for the choice.
fn laid(case: &str) -> io::Result<PathBuf> {
    let around = scratch(case);
    let _stale = fs::remove_file(around.join(KEPT));
    let shipped = around.join(SHIPPED);
    fs::create_dir_all(shipped.join(MACHINES))?;
    let models = MODELS.map(|(name, says)| (format!("{SHIPPED}/{MACHINES}/{name}.json"), says));
    let sets = [(CONFIGURATION, SETTINGS), (SET, PROFILES)];
    let sets = sets.map(|(name, says)| (name.to_string(), says));
    let mut files = sets.into_iter().chain(models);
    files.try_for_each(|(name, says)| fs::write(around.join(name), says))?;
    Ok(around)
}

fn over(around: &Path, kept: &str) -> ChosenPrinters {
    let own = InstalledStudio::at(around);
    ChosenPrinters::keeping(own, &around.join(SHIPPED), &around.join(kept))
}

fn studio(around: &Path) -> Studio {
    Studio {
        data: around.to_path_buf(),
        filaments: around.to_path_buf(),
    }
}

fn names(printers: &[Printer]) -> Vec<&str> {
    printers.iter().map(|one| one.name.as_str()).collect()
}

/// The names of the printers a locator of its own over this folder answers.
fn chosen(around: &Path) -> String {
    let answered = over(around, KEPT).printers(&studio(around)).ok();
    let (printers, _) = answered.unwrap_or_default();
    names(&printers).join(",")
}

// contract: LOC-14
#[test]
fn every_printer_chosen_or_not_is_answered_once() -> io::Result<()> {
    let around = laid("locator-every-printer")?;

    let every = over(&around, KEPT).every(&studio(&around)).ok();
    let (every, read) = every.unwrap_or_default();

    assert_eq!(names(&every), [UP, OTHER, THIRD]);
    let set_up = over(&around, KEPT).set_up(&studio(&around)).ok();
    let (set_up, _) = set_up.unwrap_or_default();
    assert_eq!(names(&set_up), [UP]);
    let sizes: Vec<String> = every.iter().map(|one| one.nozzles.join(" ")).collect();
    assert_eq!(sizes.join("|"), SIZES);
    assert!(usize::try_from(read).is_ok_and(|read| read > SETTINGS.len() + PROFILES.len()));
    Ok(())
}

// contract: LOC-15, LOC-16
#[test]
fn a_printer_chosen_stays_chosen() -> io::Result<()> {
    let around = laid("locator-a-printer-chosen")?;
    let turn = |name: &str| {
        let turned = over(&around, KEPT).turn(&studio(&around), name);
        (turned.is_ok(), chosen(&around))
    };
    let all = |names: &[&str]| (true, names.join(","));

    assert_eq!(chosen(&around), UP);
    assert_eq!(turn(THIRD), all(&[UP, THIRD]));
    assert_eq!(turn(UP), all(&[THIRD]));
    assert_eq!(turn(UP), all(&[UP, THIRD]));
    assert_eq!(turn(THIRD), all(&[UP]));
    Ok(())
}

// contract: LOC-15
#[test]
fn a_printer_chosen_by_hand_or_set_up_later_is_chosen() -> io::Result<()> {
    let around = laid("locator-a-printer-set-up-later")?;
    let turned = over(&around, KEPT).turn(&studio(&around), THIRD);

    for later in [THIRD, OTHER] {
        fs::write(around.join(CONFIGURATION), SETTINGS.replace(UP, later))?;
        assert!(chosen(&around).contains(later), "{later}: {turned:?}");
    }
    Ok(())
}

// contract: LOC-16
#[test]
fn a_printer_chosen_that_cannot_be_kept_is_refused() -> io::Result<()> {
    let around = laid("locator-a-printer-not-kept")?;
    let under_a_file = format!("{CONFIGURATION}/printers.txt");
    let locator = over(&around, &under_a_file);

    let refused = locator.turn(&studio(&around), THIRD).err();

    let reason = refused.map(|refused| refused.reason).unwrap_or_default();
    assert!(reason.contains(&under_a_file), "refused for: {reason}");
    let (still, _) = locator.printers(&studio(&around)).ok().unwrap_or_default();
    assert_eq!(names(&still), [UP]);
    Ok(())
}

// contract: LOC-18
#[test]
fn a_printer_named_is_chosen_for_one_run() -> io::Result<()> {
    let around = laid("locator-a-printer-named")?;
    let asked = [THIRD, SHIPPED].map(String::from).to_vec();

    let told = over(&around, KEPT).also(asked).printers(&studio(&around));

    let (told, _) = told.ok().unwrap_or_default();
    assert_eq!(names(&told), [UP, THIRD]);
    assert_eq!(chosen(&around), UP);
    Ok(())
}

// contract: LOC-17
#[test]
fn with_printers_chosen_studio_is_found_as_it_is() -> io::Result<()> {
    let around = laid("locator-printer-chosen-studio")?;
    let (own, over) = (InstalledStudio::at(&around), over(&around, KEPT));

    let turned = over.turn(&studio(&around), THIRD);

    assert_eq!(over.find(), own.find(), "{turned:?}");
    assert_eq!(over.is_running(), own.is_running());
    assert_eq!(fs::read_to_string(around.join(CONFIGURATION))?, SETTINGS);
    Ok(())
}
