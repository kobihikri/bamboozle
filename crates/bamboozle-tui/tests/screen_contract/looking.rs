//! Looking: clauses SCR-3 to SCR-5 and SCR-28.

use bamboozle_run::State;
use bamboozle_tui::{Call, View};

use crate::{drawn, rows};

const HOST: &str = "files.maker.example";
const WHOSE: &str = "These are the maker's own files, from the maker's own site.";
/// What the screen says of the hosts, when there are any.
const CONTACTED: &str = "contact";
const FETCHING: &str = "Fetching the maker's catalogue";
const FETCHED: &str = "Fetched the maker's catalogue";
const QUICK: u64 = 100;
const SLOW: u64 = 2300;
const SO_FAR: u64 = 120_000;
const IN_ALL: u64 = 412_000;

/// Whether any row of the drawn view holds the text.
fn shows(view: &View, text: &str) -> bool {
    rows(&drawn(view)).iter().any(|row| row.contains(text))
}

/// Looking, with one call that has not finished.
fn looking_with(millis: u64, total: Option<u64>) -> View {
    let call = Call {
        says: FETCHING.to_string(),
        bytes: SO_FAR,
        total,
        millis,
        finished: false,
    };
    View {
        calls: vec![call],
        ..View::at(State::Looking)
    }
}

// contract: SCR-3
#[test]
fn looking_names_the_hosts_and_whose_files_they_are() {
    let view = View {
        hosts: vec![HOST.to_string()],
        whose: WHOSE.to_string(),
        ..View::at(State::Looking)
    };

    assert!(shows(&view, HOST));
    assert!(shows(&view, WHOSE));
}

// contract: SCR-4
#[test]
fn a_long_call_shows_elapsed_time_and_a_short_one_only_its_sentence() {
    let finished = Call {
        says: FETCHED.to_string(),
        millis: QUICK,
        finished: true,
        ..Call::default()
    };
    let done = View {
        calls: vec![finished],
        ..View::at(State::Looking)
    };

    assert!(shows(&looking_with(SLOW, None), "2 s"));
    assert!(!shows(&looking_with(QUICK, None), FETCHING));
    assert!(shows(&done, "100 ms"));
}

// contract: SCR-5
#[test]
fn a_fetch_shows_bytes_so_far_and_the_total_when_known() {
    let known = looking_with(SLOW, Some(IN_ALL));
    let unknown = looking_with(SLOW, None);

    assert!(shows(&known, "120 kB of 412 kB"));
    assert!(shows(&unknown, "120 kB"));
    assert!(!shows(&unknown, "kB of"));
}

// contract: SCR-28
#[test]
fn where_nobody_is_contacted_only_whose_files_they_are_is_said_in_full() {
    let whose = [WHOSE, FETCHED, WHOSE].join(" ");
    let brought = View {
        whose: whose.clone(),
        ..View::at(State::Looking)
    };
    let fetched = View {
        hosts: vec![HOST.to_string()],
        ..brought.clone()
    };

    let shown = rows(&drawn(&brought)).join(" ");
    let words: Vec<&str> = shown.split_whitespace().collect();

    assert!(words.join(" ").contains(&whose), "whole: {shown}");
    assert!(!shown.contains(CONTACTED), "nobody is contacted: {shown}");
    assert!(shows(&fetched, CONTACTED));
}
