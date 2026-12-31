//! The made-up run the gallery draws: two vendors, what each offers, and
//! how a run of theirs stands in each state. Nothing here is fetched.

use bamboozle_run::State;
use bamboozle_tui::{Call, Family, Row, Stands, View, Work};

/// The calls of the made-up run: what each says, its bytes, its milliseconds.
const CALLS: &[(&str, u64, u64)] = &[
    ("Found Bambu Studio and 1 printer", 4_096, 18),
    ("Fetched the vendor's catalogue", 412_000, 380),
    ("Added the first filament, 0.4 nozzle", 2_048, 12),
];

/// The two vendors: name, site, and families as `name:filament,filament`
/// joined by `;`, an installed filament marked with a trailing `*`.
const MAKERS: [(&str, &str, &str); 2] = [
    (
        "Polymaker",
        "wiki.polymaker.com",
        "PLA:PolyLite PLA,PolyTerra PLA*;PETG:PolyLite PETG",
    ),
    (
        "eSUN",
        "www.esun3d.com",
        "PLA and PLA+:PLA+,ePLA-Matte*;PETG and ABS:ABS+",
    ),
];
const BETWEEN_FAMILIES: char = ';';
const AFTER_THE_NAME: char = ':';
const BETWEEN_FILAMENTS: char = ',';
const INSTALLED: char = '*';

/// The nozzle sizes every made-up filament is published for.
const SIZES: &str = "0.2,0.4,0.6,0.8";

/// The states in which the made-up run has a failure to show.
const WITH_A_FAILURE: [State; 2] = [State::PartlyDone, State::Failed];

/// One vendor of the made-up run: its name, its site, and what it offers.
struct Maker {
    name: &'static str,
    host: &'static str,
    families: Vec<Family>,
}

/// The name of the first vendor, or of the second.
pub fn vendor(second: bool) -> &'static str {
    maker(second).name
}

/// The made-up run as it stands in one state, for the first vendor or the
/// second.
pub fn sample(state: State, second: bool) -> View {
    let made = maker(second);
    let (adds, removes) = (presets(&made, false), presets(&made, true));
    let name = made.name;
    View {
        hosts: vec![made.host.to_string()],
        whose: format!("These are {name}'s own files, from {name}'s own site."),
        calls: CALLS.iter().map(call).collect(),
        vendor: name.to_string(),
        printer: "Bambu Lab H2C".to_string(),
        folder: "~/Library/Application Support/BambuStudio/user/default".to_string(),
        work: work(&made.families, state),
        audit: "~/.bamboozle/audit/latest.jsonl".to_string(),
        untouched: "everything else in Bambu Studio".to_string(),
        families: made.families,
        adds,
        removes,
        ..View::at(state)
    }
}

/// The presets the made-up run adds, or those it removes: the filaments
/// that are new, or those installed before and no longer wanted.
fn presets(made: &Maker, installed: bool) -> Vec<String> {
    let name = made.name;
    let rows = made.families.iter().flat_map(|family| family.rows.iter());
    let chosen = rows.filter(|row| row.installed == installed);
    let preset = |row: &Row| format!("{name} {} @Bambu Lab H2C 0.4 nozzle", row.name);
    chosen.map(preset).collect()
}

/// The change shown in hand, or failed.
const SECOND: usize = 1;
/// Why it failed: nothing, or the folder.
const WHY: [&str; 2] = ["", "Bambu Studio's folder is read-only"];

/// How each wanted change stands: the second in hand while the run works,
/// failed in the states that end with a failure, and the others made.
fn work(families: &[Family], state: State) -> Vec<Work> {
    let failing = WITH_A_FAILURE.contains(&state);
    let second = [
        [Stands::Done, Stands::Failed][usize::from(failing)],
        Stands::Getting,
    ];
    let second = second[usize::from(state == State::Applying)];
    let rows = families.iter().flat_map(|family| family.rows.iter());
    let line = |(place, row): (usize, &Row)| Work {
        name: row.name.clone(),
        removes: row.installed,
        stands: [Stands::Done, second][usize::from(place == SECOND)],
        reason: WHY[usize::from(failing && place == SECOND)].to_string(),
        ..Work::default()
    };
    rows.enumerate().map(line).collect()
}

fn call(told: &(&str, u64, u64)) -> Call {
    Call {
        says: told.0.to_string(),
        bytes: told.1,
        millis: told.2,
        finished: true,
        ..Call::default()
    }
}

/// The first vendor of the made-up run, or the second.
fn maker(second: bool) -> Maker {
    let (name, host, offered) = MAKERS[usize::from(second)];
    let families = offered.split(BETWEEN_FAMILIES).map(family).collect();
    Maker {
        name,
        host,
        families,
    }
}

/// One family from its line of the table: its name, then its filaments.
fn family(line: &str) -> Family {
    let (name, listed) = line.split_once(AFTER_THE_NAME).unwrap_or_default();
    Family {
        name: name.to_string(),
        open: true,
        rows: listed.split(BETWEEN_FILAMENTS).map(row).collect(),
    }
}

/// One filament from the table; a trailing mark says it is installed, and
/// an installed one is no longer wanted.
fn row(listed: &str) -> Row {
    let installed = listed.ends_with(INSTALLED);
    Row {
        name: listed.trim_end_matches(INSTALLED).to_string(),
        installed,
        ticked: Some(!installed),
        nozzles: SIZES.split(BETWEEN_FILAMENTS).map(String::from).collect(),
        ..Row::default()
    }
}
