//! The one place the guided command's strategies are chosen and the run is
//! called.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use bamboozle_catalogue::SiteCatalogue;
use bamboozle_cli::Plain;
use bamboozle_preset::{CatalogueSource, FolderCatalogue};
use bamboozle_run::{run, Catalogue, Clock, Face, Outcome, Ports, PresetWriter, State, Task};

use crate::args::kept_by_this_system;
use crate::arguments::{help, Arguments, CATALOGUE_DIR, CATALOGUE_URL, DRY_RUN, HELP, STUDIO_DIR};
use crate::catalogue::VENDOR_SITE;
use crate::dry_writer::DryWriter;
use crate::studio_folder::StudioFolder;
use crate::vendor_source::VendorSource;

/// The ports whose calls are recorded, and the strategy composed for each.
const RECORDED: &str = "locator catalogue acquisition writer recorder";
const COMPOSED: &str = "studio-folder vendor-source vendor-source studio-writer studio-folder";
const REAL_WRITER: &str = "studio-writer";
const DRY_WRITER: &str = "dry-run-writer";
/// What every line of a dry run begins with, and what any other begins with.
const DRY: &str = "dry run: ";
const PLAINLY: &str = "";
const BETWEEN_LABELS: char = '.';
/// The label of a site's address that names its owner, counted from the end.
const OWNER: usize = 1;
const EXIT_FAILED: u8 = 1;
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
    let given = asked.all(STUDIO_DIR).pop().map(PathBuf::from);
    let dir = given.or_else(kept_by_this_system).unwrap_or_default();
    let ended = told(asked, &StudioFolder { dir }, &vendor(asked));
    if matches!(ended, State::Done | State::Left) {
        return ExitCode::SUCCESS;
    }
    ExitCode::from(EXIT_FAILED)
}

/// The vendor, read from the folder named, or else the site named, or else
/// its own site.
fn vendor(asked: &Arguments) -> VendorSource {
    let site = asked.all(CATALOGUE_URL).pop();
    let site = site.unwrap_or(VENDOR_SITE.to_string());
    let folder = asked.all(CATALOGUE_DIR).pop();
    let source: Box<dyn CatalogueSource> = match &folder {
        Some(folder) => Box::new(FolderCatalogue::in_folder(Path::new(folder))),
        None => Box::new(SiteCatalogue::at(&site)),
    };
    let owner = VENDOR_SITE
        .rsplit(BETWEEN_LABELS)
        .nth(OWNER)
        .unwrap_or_default();
    let mut letters = owner.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    VendorSource {
        maker: first.chain(letters).collect(),
        source,
        host: folder.unwrap_or(site),
    }
}

/// Composes the ports, runs, shows the result, and answers how it ended.
fn told(asked: &Arguments, studio: &StudioFolder, vendor: &VendorSource) -> State {
    let dry = asked.has(DRY_RUN);
    let mark = if dry { DRY } else { PLAINLY };
    let say = |line: &str| said(&[mark, line].concat());
    let face = Plain::new(asked.flags(), &say);
    let outcome = ran(&face, dry, (studio, vendor));
    if dry {
        say(&format!(
            "{} would be written; nothing was",
            outcome.plan.changes.len()
        ));
    } else {
        face.result(&outcome);
    }
    outcome.ended
}

/// Chooses each port's strategy, the dry-run writer under a dry run, and
/// runs.
fn ran(face: &Plain, dry: bool, from: (&StudioFolder, &VendorSource)) -> Outcome {
    let (studio, vendor) = from;
    let strategies = composed(dry);
    let writer: &dyn PresetWriter = if dry { &DryWriter } else { studio };
    let catalogues: &[&dyn Catalogue] = &[vendor];
    let ports = Ports {
        strategies: &strategies,
        locator: studio,
        catalogues,
        acquisition: vendor,
        writer,
        recorder: studio,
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
