//! The locator contract suite: `docs/contracts/studio-locator.md`, held
//! against the installed-Studio strategy, on a data folder laid out here as
//! each system lays it out.

use bamboozle_run::{Answer, Printer, Studio, StudioLocator};
use bamboozle_studio::{InstalledStudio, StudioProcess};
use bamboozle_studio::{CONFIGURATION, DATA_FOLDER, LINUX, MACOS, WINDOWS};
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[path = "locator_contract/chosen.rs"]
mod chosen;
mod scratch;
use scratch::scratch;

/// Each system beside where, under the folder its variables name, the
/// folder of Studio's data stands.
const LAYOUTS: [(&str, &str); 3] = [
    (MACOS, "Library/Application Support"),
    (WINDOWS, ""),
    (LINUX, ""),
];
/// Studio's settings while someone is logged in, and where their filaments
/// then stand; and where they stand while nobody is.
const LOGGED_IN: &str = r#"{"app":{"preset_folder":"77001"}}"#;
const THEIR_FILAMENTS: &str = "user/77001/filament/base";
const NOBODYS_FILAMENTS: &str = "user/default/filament/base";
/// Studio's settings with two printers set up, one with two nozzles.
const SET_UP: &str = r#"{"models":[{"model":"Maker Two Sizes","nozzle_diameter":"0.25;0.55"},
    {"model":"Maker One Size","nozzle_diameter":"0.75"}]}"#;
const NOTHING: u64 = 0;

/// A Studio program that is running when first asked and has quit by the
/// time it is asked again.
struct Quitting(Cell<bool>);

impl StudioProcess for Quitting {
    fn running(&self) -> bool {
        self.0.replace(false)
    }
    fn quit(&self) -> io::Result<()> {
        Ok(())
    }
    fn reopen(&self) -> io::Result<()> {
        Ok(())
    }
}

/// The strategy on a system whose every variable names this home folder.
fn located(home: &Path, system: &str) -> InstalledStudio {
    let whose = |_: &str| Some(home.to_string_lossy().into_owned());
    InstalledStudio::on(system, &whose, Box::new(Quitting(Cell::new(true))))
}

fn weight(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

/// Lays Studio's data folder out as a system does, with these settings when
/// any are given. Answers the strategy for it, and the data folder.
fn laid(
    case: &str,
    layout: (&str, &str),
    settings: &str,
) -> io::Result<(InstalledStudio, PathBuf)> {
    let (system, under) = layout;
    let home = scratch(&format!("{case}-{system}"));
    let data = home.join(under).join(DATA_FOLDER);
    fs::create_dir_all(&data)?;
    let stated = Some(settings).filter(|settings| !settings.is_empty());
    let written = |settings| fs::write(data.join(CONFIGURATION), settings);
    stated.map_or(Ok(()), written)?;
    Ok((located(&home, system), data))
}

/// What `find` answers on one layout, beside what it should.
fn found(case: &str, layout: (&str, &str), settings: &str) -> io::Result<(Answer<Studio>, Studio)> {
    let (locator, data) = laid(case, layout, settings)?;
    let places = [(LOGGED_IN, THEIR_FILAMENTS), ("", NOBODYS_FILAMENTS)];
    let theirs = places.iter().find(|(stated, _)| *stated == settings);
    let filaments = data.join(theirs.map_or("", |(_, filaments)| filaments));
    Ok((locator.find(), Studio { data, filaments }))
}

// contract: LOC-1, LOC-6
#[test]
fn the_locator_finds_studio_on_each_systems_layout() -> io::Result<()> {
    for layout in LAYOUTS {
        let (logged_in, theirs) = found("locator-logged-in", layout, LOGGED_IN)?;
        let (nobody, default) = found("locator-nobody", layout, "")?;

        let read = weight(LOGGED_IN);
        assert_eq!(logged_in.ok(), Some((theirs, read)), "on {layout:?}");
        assert_eq!(nobody.ok(), Some((default, NOTHING)), "nobody, {layout:?}");
    }
    Ok(())
}

// contract: LOC-2
#[test]
fn no_studio_is_refused_naming_where_it_looked() {
    let home = scratch("locator-with-no-studio");

    let refused = located(&home, WINDOWS).find().err();

    let reason = refused.map(|refused| refused.reason).unwrap_or_default();
    let looked = home.join(DATA_FOLDER);
    assert!(reason.contains("no Studio"), "why: {reason}");
    assert!(
        reason.contains(&*looked.to_string_lossy()),
        "where: {reason}"
    );
}

/// What `printers` answers for a Studio folder holding these settings.
fn printers(case: &str, settings: &str) -> io::Result<Option<(Vec<Printer>, u64)>> {
    let (locator, data) = laid(case, (LINUX, ""), settings)?;
    let filaments = data.join(NOBODYS_FILAMENTS);
    Ok(locator.printers(&Studio { data, filaments }).ok())
}

// contract: LOC-3, LOC-4, LOC-6
#[test]
fn the_printers_set_up_are_answered_with_their_nozzle_sizes() -> io::Result<()> {
    let printer = |name: &str, sizes: &[&str]| Printer {
        name: name.to_string(),
        nozzles: sizes.iter().map(|size| size.to_string()).collect(),
    };

    let some = printers("locator-printers", SET_UP)?;
    let none = printers("locator-no-printer", "")?;

    let two = printer("Maker Two Sizes", &["0.25", "0.55"]);
    let one = printer("Maker One Size", &["0.75"]);
    assert_eq!(some, Some((vec![two, one], weight(SET_UP))));
    assert_eq!(none, Some((Vec::new(), NOTHING)));
    Ok(())
}

// contract: LOC-5
#[test]
fn is_running_is_asked_fresh_each_time() {
    let locator = located(&scratch("locator-asks-fresh"), MACOS);

    let seen = [locator.is_running().ok(), locator.is_running().ok()];

    assert_eq!(seen, [Some((true, NOTHING)), Some((false, NOTHING))]);
}

// contract: LOC-7
#[test]
fn a_folder_named_is_where_the_locator_looks() -> io::Result<()> {
    let named = scratch("locator-told-where").join("any name at all");
    fs::create_dir_all(&named)?;
    fs::write(named.join(CONFIGURATION), SET_UP)?;

    let locator = InstalledStudio::at(&named);
    let (found, running) = (locator.find().ok(), locator.is_running().ok());

    let (studio, read) = found.unzip();
    let set_up = studio.and_then(|studio| locator.printers(&studio).ok());
    let sizes = set_up.map(|(printers, _)| printers.len());
    assert_eq!(read, Some(weight(SET_UP)), "found in {named:?}");
    assert_eq!(sizes, Some(SET_UP.matches(r#""model""#).count()));
    assert_eq!(running, Some((false, NOTHING)));
    Ok(())
}
