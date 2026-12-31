//! The face contract suite: `docs/contracts/face.md`, held through the face
//! port alone, with the guided screen and plain lines fed the same run.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use bamboozle_cli::{Flags, Guided, Plain};
use bamboozle_run::{Change, Chosen, Face, Fate, Offer, Outcome, Plan, Preset, Record, Refusal};
use bamboozle_run::{State, Tick, Verdict};
use bamboozle_tui::{Item, View};

#[path = "face_contract/asks.rs"]
mod asks;
#[path = "face_contract/awaits.rs"]
mod awaits;
#[path = "face_contract/choices.rs"]
mod choices;
#[path = "face_contract/finds.rs"]
mod finds;
#[path = "face_contract/lines.rs"]
mod lines;
#[path = "face_contract/removes.rs"]
mod removes;
#[path = "face_contract/works.rs"]
mod works;

const HOST: &str = "presets.face-suite.example";
const WHOSE: &str = "These are the face suite manufacturer's own files.";
const ADDED: &str = "Face Suite Satin @Face Suite Printer 0.35 mm nozzle";
const REMOVED: &str = "Face Suite Gloss @Face Suite Printer 0.35 mm nozzle";
const FOLDER: &str = "face-suite-studio-folder";
const AUDIT: &str = "face-suite-audit.jsonl";
const WHY: &str = "the face suite writer was refused";
/// The material the flags ask for.
const WANTED: &str = "Satin";
const NOZZLE: &str = "0.35 mm";
const GO_AHEAD: &str = "enter";
const AGAIN: &str = "r";
const LEAVE: &str = "q";
const BYTES: u64 = 2048;
const MICROS: u128 = 5000;
const FIRST: usize = 0;
const SECOND: usize = 1;

/// What the run says to a face in one whole run, in order.
fn told(face: &dyn Face) -> Verdict {
    face.announce(&[HOST.to_string()], WHOSE);
    face.show(&finished());
    let verdict = face.review(&plan(), Path::new(FOLDER));
    face.result(&outcome());
    verdict
}

fn finished() -> Record {
    Record {
        port: "acquisition",
        operation: "package",
        micros: MICROS,
        bytes: BYTES,
        answered: true,
        ..Record::default()
    }
}

fn plan() -> Plan {
    let preset = Preset {
        name: ADDED.to_string(),
        inherits: String::new(),
        body: String::new(),
    };
    let changes = vec![Change::Add(preset), Change::Remove(REMOVED.to_string())];
    Plan { changes }
}

fn outcome() -> Outcome {
    let reason = WHY.to_string();
    let refusal = Refusal {
        reason,
        way_on: None,
    };
    Outcome {
        ended: State::PartlyDone,
        visited: Vec::new(),
        held: vec![ADDED.to_string()],
        failed: vec![(REMOVED.to_string(), refusal.clone())],
        plan: plan(),
        fates: vec![Fate::Done, Fate::Failed(refusal)],
        audit: Some(PathBuf::from(AUDIT)),
    }
}

fn ticked(offer: usize) -> Tick {
    let nozzle = NOZZLE.to_string();
    Tick { offer, nozzle }
}

/// The flags of a person who asks for these materials.
fn asking(add: &[&str], yes: bool) -> Flags {
    let add = add.iter().map(|material| material.to_string()).collect();
    Flags {
        add,
        yes,
        ..Flags::default()
    }
}

fn offers() -> Vec<Offer> {
    let offer = |material: &str| Offer {
        printer: "Face Suite Printer".to_string(),
        material: material.to_string(),
        family: "Face suite family".to_string(),
        nozzles: vec![NOZZLE.to_string()],
    };
    vec![offer(WANTED), offer("Gloss")]
}

/// Everything the page of a view tells: its rows, its details, and what it
/// says when it has no row.
fn sentences(view: &View) -> Vec<String> {
    let page = &view.page;
    let rows = page.items.iter().map(|item| item.name.clone());
    let told = page.details.iter().map(|(_, what)| what.clone());
    let mut all: Vec<String> = rows.chain(told).collect();
    all.push(page.empty.clone());
    all
}

/// The row under the cursor of the page of a view.
fn under(view: &View) -> &Item {
    &view.page.items[view.page.cursor]
}

/// A filament's own name, without the printer it is for.
fn own(name: &str) -> &str {
    name.split('@').next().unwrap_or(name).trim()
}

/// Those of these sentences that nothing said holds.
fn unsaid<'a>(expected: &[&'a str], said: &[String]) -> Vec<&'a str> {
    let has = |one: &&&str| said.iter().any(|said| said.contains(**one));
    expected.iter().filter(|one| !has(one)).copied().collect()
}

// contract: FACE-1, FACE-3, FACE-4, FACE-5, FACE-6
#[test]
fn both_faces_say_the_same_sentences_for_the_same_run() {
    let (lines, views) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let say = |line: &str| lines.borrow_mut().push(line.to_string());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let keys = RefCell::new(VecDeque::from([GO_AHEAD, LEAVE]));
    let key = || keys.borrow_mut().pop_front().unwrap_or(LEAVE).to_string();

    let plainly = told(&Plain::new(asking(&[], true), &say));
    let guided = told(&Guided::new(&show, &key));

    let (lines, views) = (lines.borrow(), views.borrow());
    let shown: Vec<String> = views.iter().flat_map(sentences).collect();
    let calls = views.iter().flat_map(|view| view.calls.iter());
    let calls: Vec<&str> = calls.map(|call| call.says.as_str()).collect();
    let expected = [HOST, WHOSE, own(ADDED), own(REMOVED), FOLDER, WHY, AUDIT];
    assert_eq!(unsaid(&expected, &lines), Vec::<&str>::new());
    assert_eq!(unsaid(&expected, &shown), Vec::<&str>::new());
    assert!(!calls.is_empty() && unsaid(&calls, &lines).is_empty());
    assert!(unsaid(&calls, &shown).is_empty());
    assert_eq!((plainly, guided), (Verdict::Approved, Verdict::Approved));
    assert!(lines.iter().any(|line| line.contains(&BYTES.to_string())));
}

// contract: FACE-2, FACE-7
#[test]
fn plain_lines_never_wait_for_a_key() {
    let say = |_: &str| {};
    let ticks = vec![ticked(FIRST)];
    let views = RefCell::new(Vec::new());
    let show = |view: &View| views.borrow_mut().push(view.clone());
    let key = || AGAIN.to_string();
    let installed = [ADDED.to_string()];
    let without = Plain::new(asking(&[], false), &say);
    let with = Plain::new(asking(&[WANTED], true), &say);

    let answered = with.choose(&offers(), &[]);
    let refused = without.review(&plan(), Path::new(FOLDER));
    let opened = Guided::new(&show, &key).choose(&offers(), &installed);

    assert_eq!(answered, Chosen::Ticks(ticks.clone()));
    assert_eq!(refused, Verdict::Quit);
    assert_eq!(opened, Chosen::Ticks(ticks));
}
