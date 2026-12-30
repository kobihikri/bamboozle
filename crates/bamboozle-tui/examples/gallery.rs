//! Prints the guided screen as text, state after state: one made-up run
//! through the whole path, for reading the screens as they are today.
//!
//! `gallery [wide] [tall] [state]`: the window's size, 80 by 24 unless
//! given, and a state's name to print that one alone.

use std::env::args;

use bamboozle_run::State;
use bamboozle_tui::{draw, Call, Family, Row, View};
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::Terminal;

const WIDE: u16 = 80;
const TALL: u16 = 24;
const AFTER_THE_PROGRAM: usize = 1;
const AFTER_THE_SIZE: usize = 3;
const ONE_CELL: usize = 1;
const NAME: &str = "Polymaker PolyLite PLA @Bambu Lab H2C 0.4 nozzle";
const GONE: &str = "Polymaker PolyTerra PLA @Bambu Lab H2C 0.4 nozzle";

/// The calls of the made-up run: what each says, its bytes, its milliseconds.
const CALLS: &[(&str, u64, u64)] = &[
    ("Found Bambu Studio and 1 printer", 4_096, 18),
    ("Fetched the Polymaker catalogue", 412_000, 380),
    ("Added PolyLite PLA, 0.4 nozzle", 2_048, 12),
];

/// The states in which the made-up run has a failure to show.
const WITH_A_FAILURE: [State; 2] = [State::PartlyDone, State::Failed];

fn main() {
    let numbers = args().skip(AFTER_THE_PROGRAM);
    let mut numbers = numbers.filter_map(|size| size.parse().ok());
    let size = (
        numbers.next().unwrap_or(WIDE),
        numbers.next().unwrap_or(TALL),
    );
    let only = args().nth(AFTER_THE_SIZE).unwrap_or_default();
    let states = State::ALL.into_iter().map(|state| (name(state), state));
    for (name, state) in states.filter(|(name, _)| name.contains(&only)) {
        println!("{name}");
        let rows = drawn(&sample(state), size);
        rows.iter().for_each(|row| println!("{row}"));
    }
}

fn name(state: State) -> String {
    format!("{state:?}")
}

/// One view drawn in a window of that size, as rows of text.
fn drawn(view: &View, size: (u16, u16)) -> Vec<String> {
    let Ok(mut terminal) = Terminal::new(TestBackend::new(size.0, size.1));
    if let Err(failure) = terminal.draw(|frame| draw(view, frame)) {
        return vec![failure.to_string()];
    }
    let wide = usize::from(size.0).max(ONE_CELL);
    let text = |row: &[Cell]| row.iter().map(Cell::symbol).collect();
    let rows = terminal.backend().buffer().content.chunks(wide);
    rows.map(text).collect()
}

/// The made-up run as it stands in one state.
fn sample(state: State) -> View {
    let failed = vec![(
        GONE.to_string(),
        "Bambu Studio's folder is read-only".to_string(),
    )];
    let failing = WITH_A_FAILURE.contains(&state);
    View {
        hosts: vec!["wiki.polymaker.com".to_string()],
        whose: "These are Polymaker's own files, from Polymaker's own site.".to_string(),
        calls: CALLS.iter().map(call).collect(),
        vendor: "Polymaker".to_string(),
        printer: "Bambu Lab H2C".to_string(),
        families: families(),
        adds: vec![NAME.to_string()],
        removes: vec![GONE.to_string()],
        folder: "~/Library/Application Support/BambuStudio/user/default".to_string(),
        planned: CALLS.len(),
        failed: failed.into_iter().filter(|_| failing).collect(),
        audit: "~/.bamboozle/audit/latest.jsonl".to_string(),
        untouched: "everything else in Bambu Studio".to_string(),
        ..View::at(state)
    }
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

/// The made-up catalogue: two families, one filament installed already.
fn families() -> Vec<Family> {
    let rigid = [("PolyLite PLA", false), ("PolyTerra PLA", true)];
    let tough = [("PolyLite PETG", false)];
    vec![family("PLA", &rigid), family("PETG", &tough)]
}

fn family(name: &str, listed: &[(&str, bool)]) -> Family {
    let row = |named: &(&str, bool)| Row {
        name: named.0.to_string(),
        installed: named.1,
        nozzles: ["0.2", "0.4", "0.6", "0.8"].map(String::from).to_vec(),
        ..Row::default()
    };
    Family {
        name: name.to_string(),
        open: true,
        rows: listed.iter().map(row).collect(),
    }
}
