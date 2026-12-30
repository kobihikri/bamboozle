//! Reviewing: clauses SCR-10 and SCR-11.

use bamboozle_run::State;
use bamboozle_tui::View;

use crate::{drawn, rows};

const WRITES: &str = "go ahead";
const FIRST: &str = "Acme Matte @Printer Nine 0.4 nozzle";
const SECOND: &str = "Acme Silk @Printer Nine 0.4 nozzle";
const OLD: &str = "Acme Old @Printer Nine 0.4 nozzle";
const FOLDER: &str = "/home/someone/BambuStudio/user/default/filament";

/// Whether any row of the drawn view holds the text.
fn has(view: &View, text: &str) -> bool {
    rows(&drawn(view)).iter().any(|row| row.contains(text))
}

/// A state with a plan of two additions and one removal.
fn planned(state: State) -> View {
    View {
        adds: vec![FIRST.to_string(), SECOND.to_string()],
        removes: vec![OLD.to_string()],
        folder: FOLDER.to_string(),
        ..View::at(state)
    }
}

// contract: SCR-10
#[test]
fn reviewing_lists_each_change_and_the_folder() {
    let view = planned(State::Reviewing);
    let lines = [
        FOLDER,
        "+ Acme Matte @Printer Nine 0.4 nozzle",
        "+ Acme Silk @Printer Nine 0.4 nozzle",
        "− Acme Old @Printer Nine 0.4 nozzle",
        "2 to add · 1 to remove",
        "Nothing else in Bambu Studio is touched",
    ];

    let missing: Vec<&str> = lines.into_iter().filter(|line| !has(&view, line)).collect();

    assert_eq!(missing, Vec::<&str>::new());
}

// contract: SCR-11
#[test]
fn only_reviewing_offers_the_key_that_writes() {
    let waiting = planned(State::WaitingForStudio);
    let offering: Vec<State> = State::ALL
        .into_iter()
        .filter(|state| has(&planned(*state), WRITES))
        .collect();

    assert_eq!(offering, [State::Reviewing]);
    assert!(has(&waiting, "close Bambu Studio"));
    assert!(has(&waiting, "checking again"));
}

// contract: SCR-10
#[test]
fn an_empty_plan_says_nothing_will_change() {
    let view = View::at(State::Reviewing);

    assert!(has(&view, "Nothing will change"));
    assert!(!has(&view, WRITES));
}
