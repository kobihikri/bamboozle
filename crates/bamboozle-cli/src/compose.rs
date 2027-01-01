//! The one place the command's strategies are composed and the run is
//! called.

use std::cell::RefCell;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

use bamboozle_catalogue::Awaited;
use bamboozle_cli::{Guided, Plain};
use bamboozle_run::{run, Acquisition, Catalogue, Clock, Face, Outcome, Ports, Task};
use bamboozle_studio::{Browser, DryRun};
use bamboozle_tui::{Manner, Marks, View};

use crate::arguments::{help, Arguments, DRY_RUN, HELP};
use crate::chosen::{chosen, named, set, Chosen};
use crate::exit::code;
use crate::knowing::known;
use crate::shown::asked;
use crate::terminal::{interactive, Screen};

/// The ports whose calls are recorded, and the strategy composed for each.
const RECORDED: &str = "locator catalogue acquisition writer recorder";
const COMPOSED: &str = "installed-studio vendor fetch-or-bring folder-writer audit-file";
const REAL_WRITER: &str = "folder-writer";
const DRY_WRITER: &str = DryRun::NAME;
/// What every line of a dry run begins with, and what any other begins with.
const DRY: &str = "dry run: ";
const PLAINLY: &str = "";
const END_OF_LINE: char = '\n';

/// The clock every call is timed by: microseconds since the run began.
struct Started(Instant);

impl Clock for Started {
    fn now(&self) -> u128 {
        self.0.elapsed().as_micros()
    }
}

/// Says one line on standard output.
fn said(line: &str) {
    let mut whole = line.to_string();
    whole.push(END_OF_LINE);
    let _sent = io::stdout().write_all(whole.as_bytes());
}

/// Runs the guided command for these arguments and answers its exit code.
pub fn guided(asked: &Arguments) -> ExitCode {
    if asked.has(HELP) {
        said(&help());
        return ExitCode::SUCCESS;
    }
    code(&told(asked))
}

/// Runs on the guided screen in a terminal that can be taken, in plain
/// lines otherwise or when asked to.
fn told(asked: &Arguments) -> Outcome {
    let wanted = !asked.plainly() && interactive();
    match wanted.then(Screen::open) {
        Some(Ok(screen)) => on_screen(asked, &screen),
        _ => plainly(asked, &chosen(asked)),
    }
}

/// How the screen is drawn here: in the marks this terminal has, and saying
/// that nothing is written when it is a dry run, or that it is written to
/// another folder than the person's own.
fn manner(run: &Arguments) -> Manner {
    let (ascii, terminal) = asked(&set);
    Manner {
        marks: Marks::chosen(ascii.as_deref(), terminal.as_deref()),
        dry_run: run.has(DRY_RUN),
        elsewhere: named(run).is_some(),
        ..Manner::default()
    }
}

/// Composes the guided face over the screen and runs until the person leaves
/// instead of going back; each run has strategies, and an audit, of its own.
fn on_screen(asked: &Arguments, screen: &Screen) -> Outcome {
    let (show, key) = (|view: &View| screen.show(view), || screen.key());
    let dry = asked.has(DRY_RUN);
    let strategies = RefCell::new(chosen(asked));
    let now = || screen.waiting();
    let known = || known(&strategies.borrow());
    let face = Guided::new(&show, &key).hearing(&now).knowing(&known);
    let face = face.shown_as(manner(asked));
    loop {
        let outcome = awaiting(&face, (screen, dry), &strategies.borrow());
        face.result(&outcome);
        if !face.went_back() {
            return outcome;
        }
        strategies.replace(chosen(asked));
    }
}

/// Runs on the guided screen, where a file only the person can download is
/// waited for with its page open in their browser. A page nothing opened is
/// named on the screen all the same.
fn awaiting(face: &Guided, (screen, dry): (&Screen, bool), chosen: &Chosen) -> Outcome {
    let browser = Browser::on(env::consts::OS, set("BROWSER"));
    let open = |page: &str| {
        let _opened = browser.open(page);
        face.awaiting(chosen.esun.package_name(), page);
    };
    let go_on = || screen.pause() && face.waits();
    let arrivals = Awaited::over(&chosen.arrivals, &open, &go_on);
    ran(face, (dry, &arrivals), chosen)
}

/// Composes the plain face, runs, shows the result, and answers how it
/// ended.
fn plainly(asked: &Arguments, chosen: &Chosen) -> Outcome {
    let dry = asked.has(DRY_RUN);
    let mark = if dry { DRY } else { PLAINLY };
    let say = |line: &str| said(&[mark, line].concat());
    let face = Plain::new(asked.flags(), &say);
    let outcome = ran(&face, (dry, &chosen.arrivals), chosen);
    if dry {
        say(&format!(
            "{} would be written; nothing was",
            outcome.plan.changes.len()
        ));
    } else {
        face.result(&outcome);
    }
    outcome
}

/// Runs on the strategies chosen, each call recorded under its name.
fn ran(face: &dyn Face, (dry, acquisition): (bool, &dyn Acquisition), chosen: &Chosen) -> Outcome {
    let strategies = composed(dry);
    let catalogues: &[&dyn Catalogue] = &[&chosen.polymaker, chosen.esun.as_ref()];
    let ports = Ports {
        strategies: &strategies,
        locator: &chosen.locator,
        catalogues,
        acquisition,
        writer: chosen.writer.as_ref(),
        recorder: &chosen.recorder,
        face,
        clock: &Started(Instant::now()),
    };
    let task = Task {
        dry_run: dry,
        ..Task::default()
    };
    run(&task, &ports)
}

/// Each recorded port with the name of the strategy composed for it.
fn composed(dry: bool) -> Vec<(&'static str, &'static str)> {
    let writer = if dry { DRY_WRITER } else { REAL_WRITER };
    let named = |name| if name == REAL_WRITER { writer } else { name };
    let real = COMPOSED.split_whitespace().map(named);
    RECORDED.split_whitespace().zip(real).collect()
}
