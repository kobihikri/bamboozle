//! The writer at its edges: what already stands, what is already gone,
//! what the disk refuses, and a vendor's file that makes no such preset.

use bamboozle_run::{Change, Files, Preset, PresetWriter, Studio};
use bamboozle_studio::{DryRun, FolderWriter};
use std::fs;
use std::io;

use super::made_folder::{add, files, gone, studio, within, writer};
use super::support::system_dir;
use super::{why, CHEAP, MATTE, NOTHING, SILK};

/// What a file that is no JSON holds, and a name standing where a file or
/// a folder is looked for.
const NO_JSON: &str = "not a preset at all";
const IN_THE_WAY: &str = "something";
/// Words of each refusal.
const INHERITING: &str = "inherits from a system preset";
const NOT_MADE: &str = "not a preset the vendor's file makes";
const UNNOTED: &str = "could not be noted";

/// The change with what it adds altered.
fn altered(change: Change, alter: impl Fn(&mut Preset)) -> Change {
    match change {
        Change::Add(mut preset) => {
            alter(&mut preset);
            Change::Add(preset)
        }
        other => other,
    }
}

/// A folder with one filament of the tool's in it.
fn holding(case: &str) -> (FolderWriter, Studio, bool) {
    let (writer, studio) = studio(case);
    let added = writer.apply(&studio, &add(MATTE, CHEAP)).is_ok();
    (writer, studio, added)
}

// contract: WRI-9
#[test]
fn an_addition_that_already_stands_touches_nothing() {
    let (real, studio, added) = holding("writer-stands-already");
    let dry = DryRun::of(writer(&studio));

    let again = real.apply(&studio, &add(MATTE, CHEAP)).ok();
    let would = dry.apply(&studio, &add(MATTE, CHEAP)).ok();

    assert!(added, "written once before");
    assert_eq!(again, Some((Files::default(), NOTHING)));
    assert_eq!(would, again, "and the dry run says the same");
}

// contract: WRI-10
#[test]
fn a_removal_with_a_file_already_gone_takes_the_rest() -> io::Result<()> {
    let (writer, studio, added) = holding("writer-half-gone");
    let [preset, info] = files(&studio, MATTE);
    fs::remove_file(&info)?;

    let taken = writer.apply(&studio, &gone(MATTE)).ok();

    let removed = vec![preset];
    let touched = Files {
        removed,
        ..Files::default()
    };
    assert!(added, "the write before it");
    assert_eq!(taken, Some((touched, NOTHING)));
    assert!(within(&studio.filaments).is_empty());
    Ok(())
}

// contract: WRI-11
#[test]
fn a_removal_the_disk_refuses_is_refused_naming_the_file() -> io::Result<()> {
    let (writer, studio, added) = holding("writer-cannot-remove");
    let [_, info] = files(&studio, MATTE);
    fs::remove_file(&info)?;
    fs::create_dir_all(info.join(IN_THE_WAY))?;

    let refused = why(writer.apply(&studio, &gone(MATTE)).err());

    let named = info.display().to_string();
    assert!(added && refused.contains(&named), "not removed: {refused}");
    Ok(())
}

// contract: WRI-3
#[test]
fn a_name_an_inheriting_preset_of_the_users_holds_is_refused() -> io::Result<()> {
    let (writer, studio) = studio("writer-twin");
    let [standalone, _] = files(&studio, SILK);
    let beside = studio.filaments.parent().unwrap_or(&studio.filaments);
    let twin = beside.join(standalone.file_name().unwrap_or_default());
    fs::create_dir_all(beside)?;
    fs::write(&twin, NO_JSON)?;

    let refused = why(writer.apply(&studio, &add(SILK, CHEAP)).err());

    assert!(refused.contains(INHERITING), "the twin: {refused}");
    assert_eq!(within(beside), vec![twin]);
    Ok(())
}

// contract: WRI-12
#[test]
fn a_vendors_file_that_makes_no_such_preset_is_refused() {
    let (writer, studio) = studio("writer-not-the-vendors");
    let unread = altered(add(MATTE, CHEAP), |preset| {
        preset.body = NO_JSON.to_string()
    });
    let misnamed = altered(add(MATTE, CHEAP), |preset| preset.name = SILK.to_string());

    let no_file = why(writer.apply(&studio, &unread).err());
    let no_such = why(writer.apply(&studio, &misnamed).err());

    assert!(!no_file.is_empty(), "a file that does not read");
    assert!(no_such.contains(NOT_MADE), "another name: {no_such}");
    assert!(within(&studio.filaments).is_empty());
}

// contract: WRI-13
#[test]
fn an_addition_that_cannot_be_noted_as_the_tools_says_so() -> io::Result<()> {
    let (_, studio) = studio("writer-cannot-note");
    fs::create_dir_all(&studio.data)?;
    let blocked = studio.data.join(IN_THE_WAY);
    fs::write(&blocked, NO_JSON)?;
    let writer = FolderWriter::keeping(&system_dir(), &blocked.join(IN_THE_WAY));

    let refused = why(writer.apply(&studio, &add(MATTE, CHEAP)).err());

    assert!(refused.contains(UNNOTED), "unnoted: {refused}");
    Ok(())
}
