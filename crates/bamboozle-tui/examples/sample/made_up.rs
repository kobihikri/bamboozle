//! The made-up run the gallery draws: two vendors, what each offers, and
//! how a run of theirs stands in each state. Nothing here is fetched.

use bamboozle_run::State;
use bamboozle_tui::{Call, Family, Row, View};

/// The calls of the made-up run: what each says, its bytes, its milliseconds.
const CALLS: &[(&str, u64, u64)] = &[
    ("Found Bambu Studio and 1 printer", 4_096, 18),
    ("Fetched the vendor's catalogue", 412_000, 380),
    ("Added the first filament, 0.4 nozzle", 2_048, 12),
];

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
        planned: adds.len() + removes.len(),
        failed: failures(&removes, state),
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

/// What failed, in the states that end with a failure: every removal.
fn failures(removes: &[String], state: State) -> Vec<(String, String)> {
    let why = "Bambu Studio's folder is read-only";
    let failing = WITH_A_FAILURE.contains(&state);
    let failed = removes.iter().filter(|_| failing);
    failed.map(|gone| (gone.clone(), why.to_string())).collect()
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
    if second {
        let rigid = [("PLA+", false), ("ePLA-Matte", true)];
        let tough = [("ABS+", false)];
        let families = vec![
            family("PLA and PLA+", &rigid),
            family("PETG and ABS", &tough),
        ];
        return Maker {
            name: "eSUN",
            host: "www.esun3d.com",
            families,
        };
    }
    let rigid = [("PolyLite PLA", false), ("PolyTerra PLA", true)];
    let tough = [("PolyLite PETG", false)];
    let families = vec![family("PLA", &rigid), family("PETG", &tough)];
    Maker {
        name: "Polymaker",
        host: "wiki.polymaker.com",
        families,
    }
}

fn family(name: &str, listed: &[(&str, bool)]) -> Family {
    let row = |named: &(&str, bool)| Row {
        name: named.0.to_string(),
        installed: named.1,
        ticked: Some(!named.1),
        nozzles: ["0.2", "0.4", "0.6", "0.8"].map(String::from).to_vec(),
        ..Row::default()
    };
    Family {
        name: name.to_string(),
        open: true,
        rows: listed.iter().map(row).collect(),
    }
}
