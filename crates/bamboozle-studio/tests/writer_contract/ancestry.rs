//! What a vendor's file draws on among Studio's own profiles: its parent,
//! wherever it lies, and the templates it names, each on a copy of the
//! fixture's profiles changed for the case.

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_run::{Generics, PresetWriter, Studio};
use bamboozle_studio::{FolderWriter, StudioGenerics};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::made_folder::{add, add_over, own_system, studio, systems, within};
use super::{why, CHEAP, MATTE};

/// A folder made inside the profiles, and what a file that is no JSON holds.
const DEEPER: &str = "deeper";
const DOT: &str = ".";
const NO_PROFILE: &str = "not a profile at all";
/// A profile written for a case, and a template nothing holds.
const TWICE: &str = "Drawn On Twice";
const ABSENT: &str = "A Template Studio Never Shipped";
/// The words a generic preset is called by, and how many the fixture holds.
const KIND: usize = 2;

/// A writer over a system of this case's own, and the Studio it writes in.
fn over(case: &str, system: &Path) -> (FolderWriter, Studio) {
    let (_, studio) = studio(case);
    let record = studio.data.join(DEEPER);
    (FolderWriter::keeping(system, &record), studio)
}

/// Where the profile of a name lies among the profiles.
fn profile(profiles: &Path, name: &str) -> PathBuf {
    let mut file = profiles.join(name).into_os_string();
    file.push(DOT);
    file.push(PRESET_EXTENSION);
    PathBuf::from(file)
}

// contract: WRI-14
#[test]
fn a_parent_is_found_in_whatever_folder_of_the_profiles_it_lies() -> io::Result<()> {
    let (system, profiles) = own_system("writer-parent-deeper-system");
    let parent = profile(&profiles, &systems());
    fs::create_dir_all(profiles.join(DEEPER))?;
    fs::rename(&parent, profile(&profiles.join(DEEPER), &systems()))?;
    let (writer, studio) = over("writer-parent-deeper", &system);

    let added = writer.apply(&studio, &add(MATTE, CHEAP));

    assert_eq!(why(added.err()), String::new());
    Ok(())
}

// contract: WRI-15
#[test]
fn what_a_parent_draws_on_twice_is_drawn_on_once() -> io::Result<()> {
    let (system, profiles) = own_system("writer-parent-twice-system");
    let parent = systems();
    let twice = format!(r#"{{"name":"{TWICE}","inherits":"{parent}","include":["{parent}"]}}"#);
    fs::write(profile(&profiles, TWICE), twice)?;
    let (writer, studio) = over("writer-parent-twice", &system);

    let added = writer.apply(&studio, &add_over(MATTE, CHEAP, (TWICE, "")));

    assert_eq!(why(added.err()), String::new());
    Ok(())
}

// contract: WRI-16
#[test]
fn a_template_the_vendors_file_names_must_be_one_studio_holds() {
    let (system, _) = own_system("writer-templates-system");
    let (writer, studio) = over("writer-templates", &system);
    let naming = |template: &str| format!(r#""include":["{template}"],"#);
    let held = add_over(MATTE, CHEAP, (&systems(), &naming(&systems())));
    let lacking = add_over(MATTE, CHEAP, (&systems(), &naming(ABSENT)));

    let refused = why(writer.apply(&studio, &lacking).err());
    let added = writer.apply(&studio, &held);

    assert!(refused.contains(ABSENT), "names the template: {refused}");
    assert_eq!(why(added.err()), String::new());
}

// contract: WRI-17
#[test]
fn a_parent_that_does_not_read_or_is_not_held_is_refused_by_name() -> io::Result<()> {
    let (system, profiles) = own_system("writer-parent-unread-system");
    fs::write(profile(&profiles, &systems()), NO_PROFILE)?;
    let described = within(&system).into_iter().find(|entry| entry.is_file());
    fs::remove_file(described.unwrap_or_default())?;
    let (writer, studio) = over("writer-parent-unread", &system);

    let unread = why(writer.apply(&studio, &add(MATTE, CHEAP)).err());
    let lacking = add_over(MATTE, CHEAP, (ABSENT, ""));
    let unheld = why(writer.apply(&studio, &lacking).err());

    assert!(unread.contains(&systems()), "names the parent: {unread}");
    assert!(unheld.contains(ABSENT), "names what is not held: {unheld}");
    Ok(())
}

// contract: GEN-3
#[test]
fn studio_tells_its_generic_presets_and_who_they_are_for() -> io::Result<()> {
    let (system, profiles) = own_system("studio-generics");
    let named = systems();
    let words: Vec<&str> = named.split_whitespace().take(KIND).collect();
    let kind = words.join(" ");
    fs::write(profile(&profiles, &format!("{kind} Torn")), NO_PROFILE)?;
    let told = StudioGenerics::under(&system);
    let none = StudioGenerics::under(&profiles);

    let held = told.held();

    let names: Vec<&String> = held.iter().map(|(name, _)| name).collect();
    let printers = held.iter().find(|(name, _)| *name == systems());
    let printer = printers.and_then(|(_, printers)| printers.first().cloned());
    let parent = told.parent(&kind, &printer.unwrap_or_default());
    assert_eq!(parent, Some(systems()), "for the printer it lists");
    assert!(
        names.iter().all(|name| name.starts_with(&kind)),
        "{names:?}"
    );
    assert_eq!(names.len(), KIND, "and no torn one: {names:?}");
    assert!(none.held().is_empty(), "no profiles, no generics");
    Ok(())
}
