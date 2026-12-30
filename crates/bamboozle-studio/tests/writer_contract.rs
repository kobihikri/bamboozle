//! The writer contract suite: `docs/contracts/preset-writer.md`, held
//! against the Studio-folder strategy on a folder made here, over the
//! fixture copy of Studio's system presets.

use bamboozle_run::{Files, Plan, PresetWriter, Refusal};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[path = "writer_contract/ancestry.rs"]
mod ancestry;
#[path = "writer_contract/edges.rs"]
mod edges;
mod made_folder;
mod scratch;
mod support;
use bamboozle_studio::DryRun;
use made_folder::{add, answers, files, gone, read, snapshot, studio, systems, within, writer};

/// Two filaments of a made-up vendor, and two prices one is sold at.
const MATTE: &str = "Maker Matte PLA @Bambu Lab H2C 0.4 nozzle";
const SILK: &str = "Maker Silk PLA @Bambu Lab H2C 0.4 nozzle";
const GLOSS: &str = "Maker Gloss PLA @Bambu Lab H2C 0.4 nozzle";
const CHEAP: &str = "21.25";
const DEAR: &str = "23.75";
/// What Studio's own file of a user's filament states, whatever it holds:
/// the user as its origin, no parent, an id, and its parent's settings.
const OWN_FORM: [&str; 4] = [
    r#""from": "User""#,
    r#""inherits": """#,
    r#""filament_id": "P"#,
    r#""pre_start_fan_time": ["#,
];
/// The info file of a preset the cloud has never seen, up to its time; as
/// a sync leaves it, timed far ahead of any clock here; and as it stands
/// once the preset is written again.
const NEVER_SYNCED: &str = "sync_info = \nuser_id = \nsetting_id = \nbase_id = \nupdated_time = ";
const SYNCED: &str =
    "sync_info = \nuser_id = 5150\nsetting_id = PFUS0a1b2c3d\nbase_id = \nupdated_time = 4102444800\n";
const OUTRANKING: &str =
    "sync_info = update\nuser_id = 5150\nsetting_id = PFUS0a1b2c3d\nbase_id = \nupdated_time = 4102444801\n";
/// A preset the user made in Studio, and how each holder of a name is named.
const USERS_OWN: &str = r#"{"name":"made in Studio by its user"}"#;
const HELD_BY_THE_USER: &str = "your own";
const HELD_BY_STUDIO: &str = "system preset";
const CUT: &str = "the disk gave out";
const NOTHING: u64 = 0;

fn why(refused: Option<Refusal>) -> String {
    refused.map(|refused| refused.reason).unwrap_or_default()
}

/// A way of placing a finished file that never places it.
fn cut_short(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::other(CUT))
}

// contract: WRI-1, WRI-7
#[test]
fn an_addition_is_written_in_studios_own_form() -> io::Result<()> {
    let (writer, studio) = studio("writer-adds");
    let pair = files(&studio, MATTE);

    let added = writer.apply(&studio, &add(MATTE, CHEAP)).ok();

    let (written, beside, bytes) = read(&pair)?;
    let created = pair.to_vec();
    let touched = Files {
        created,
        ..Files::default()
    };
    let stated = OWN_FORM.into_iter().filter(|line| written.contains(line));
    assert_eq!(added, Some((touched, bytes)));
    assert_eq!(stated.count(), OWN_FORM.len(), "in {written}");
    assert!(written.contains(MATTE), "named in {written}");
    assert!(beside.starts_with(NEVER_SYNCED), "beside it: {beside}");
    Ok(())
}

// contract: WRI-4, WRI-7
#[test]
fn an_addition_written_again_outranks_the_cloud_copy() -> io::Result<()> {
    let (writer, studio) = studio("writer-adds-again");
    let pair = files(&studio, MATTE);
    let first = writer.apply(&studio, &add(MATTE, CHEAP)).is_ok();
    let [_, info] = &pair;
    fs::write(info, SYNCED)?;

    let again = writer.apply(&studio, &add(MATTE, DEAR)).ok();

    let (written, beside, bytes) = read(&pair)?;
    let changed = pair.to_vec();
    let touched = Files {
        changed,
        ..Files::default()
    };
    assert!(first, "the first write");
    assert_eq!(again, Some((touched, bytes)));
    assert_eq!(beside, OUTRANKING);
    assert!(written.contains(DEAR), "the newer price in {written}");
    Ok(())
}

// contract: WRI-2, WRI-7
#[test]
fn a_removal_touches_only_what_this_tool_installed() -> io::Result<()> {
    let (writer, studio) = studio("writer-removes");
    let [users, _] = files(&studio, SILK);
    let added = writer.apply(&studio, &add(MATTE, CHEAP)).is_ok();
    fs::write(&users, USERS_OWN)?;

    let refused = writer.apply(&studio, &gone(SILK));
    let taken = writer.apply(&studio, &gone(MATTE));

    let removed = files(&studio, MATTE).to_vec();
    let touched = Files {
        removed,
        ..Files::default()
    };
    assert!(added && why(refused.err()).contains(SILK), "left alone");
    assert_eq!(taken.ok(), Some((touched, NOTHING)));
    assert_eq!(fs::read_to_string(&users)?, USERS_OWN);
    assert_eq!(within(&studio.filaments), vec![users]);
    Ok(())
}

// contract: WRI-3
#[test]
fn a_name_already_held_is_refused_naming_the_holder() -> io::Result<()> {
    let (writer, studio) = studio("writer-collides");
    let [users, _] = files(&studio, SILK);
    fs::create_dir_all(&studio.filaments)?;
    fs::write(&users, USERS_OWN)?;

    let theirs = why(writer.apply(&studio, &add(SILK, CHEAP)).err());
    let studios = why(writer.apply(&studio, &add(&systems(), CHEAP)).err());

    assert!(theirs.contains(HELD_BY_THE_USER), "the user's: {theirs}");
    assert!(studios.contains(HELD_BY_STUDIO), "Studio's: {studios}");
    assert_eq!(fs::read_to_string(&users)?, USERS_OWN);
    assert_eq!(within(&studio.filaments), vec![users]);
    Ok(())
}

// contract: WRI-5
#[test]
fn an_interrupted_write_leaves_no_partial_file() {
    let (writer, studio) = studio("writer-interrupted");
    let writer = writer.placing(cut_short);

    let refused = why(writer.apply(&studio, &add(MATTE, CHEAP)).err());
    let noted = writer.apply(&studio, &gone(MATTE));

    assert!(refused.contains(CUT), "why: {refused}");
    assert_eq!(within(&studio.filaments), Vec::<PathBuf>::new());
    assert!(noted.is_err(), "nothing installed, so nothing to remove");
}

// contract: WRI-6
#[test]
fn verify_answers_per_change() {
    let (writer, studio) = studio("writer-verifies");
    let added = writer.apply(&studio, &add(MATTE, CHEAP)).is_ok();
    let adds = [add(MATTE, CHEAP), add(MATTE, DEAR), add(SILK, CHEAP)];
    let changes = adds.into_iter().chain([gone(SILK), gone(MATTE)]).collect();

    let held = writer.verify(&studio, &Plan { changes }).ok();

    let each = vec![true, false, false, true, false];
    assert!(added, "the one addition applied");
    assert_eq!(held, Some((each, NOTHING)));
}

// contract: WRI-1, WRI-2, WRI-6, WRI-7, WRI-8
#[test]
fn the_dry_run_reports_and_leaves_the_folder_unchanged() -> io::Result<()> {
    let (real, studio) = studio("writer-dry");
    let (dry, [users, _]) = (DryRun::of(writer(&studio)), files(&studio, SILK));
    let set_up = real.apply(&studio, &add(MATTE, CHEAP)).is_ok();
    fs::write(&users, USERS_OWN)?;
    let adds = [
        add(MATTE, DEAR),
        add(SILK, CHEAP),
        add(GLOSS, CHEAP),
        add(&systems(), CHEAP),
    ];
    let changes = adds.into_iter().chain([gone(MATTE), gone(SILK)]).collect();
    let (plan, before) = (Plan { changes }, snapshot(&studio.data));

    let would = answers(&dry, &studio, &plan);
    let (held, after) = (dry.verify(&studio, &plan).ok(), snapshot(&studio.data));
    let did = answers(&real, &studio, &plan);

    let each = vec![true, false, true, false, true, false];
    assert!(set_up && before == after, "nothing written");
    assert_eq!(would, did, "as the writer then answers");
    assert_eq!(held, Some((each, NOTHING)));
    Ok(())
}
