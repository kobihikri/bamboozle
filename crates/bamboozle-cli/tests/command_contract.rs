//! The command contract suite: `docs/contracts/command.md`, held by running
//! the built program against a Studio folder and a vendor source made here.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Where the vendor's stored presets are kept; Studio's own profiles are
/// beside them.
const KEPT: &str = "../../fixtures/golden";
const VENDOR_PRESET: &str = "polymaker-ht-pla-pro-h2c/source.json";
const STUDIO_PROFILES: &str = "../studio-system";
const WRITTEN: &str = "Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle.json";
const ADDITION: &str = "Add Polymaker HT-PLA Pro @Bambu Lab H2C 0.4 nozzle";
/// What stands between the material and the machine in a preset's name.
const FOR: char = '@';
const BETWEEN_WORDS: char = '-';
/// The name of the file listing what a vendor offers, without its kind.
const INDEX: &str = "index";
const SIZE: &str = " 0.4 nozzle";
const STORED_AS: &str = "stored/one.json";
/// What a line carrying a call's bytes and time holds.
const MEASURED: &str = " B in | ms";
/// Every flag the command takes, and where each stands in this list.
const FLAGS: &str = "--plain --yes --vendor --printer --add --remove --nozzle --dry-run \
    --studio-dir --catalogue-dir --catalogue-url --version --help";
const BETWEEN_NUMBERS: char = '.';
const PLAIN: usize = 0;
const YES: usize = 1;
const ADD: usize = 4;
const STUDIO_DIR: usize = 8;
const CATALOGUE_DIR: usize = 9;
const VERSION: usize = 11;
const HELP: usize = 12;

/// The program's name: the package's, without what marks the command crate.
fn name() -> &'static str {
    let package = env!("CARGO_PKG_NAME");
    package.split(BETWEEN_WORDS).next().unwrap_or_default()
}

/// The built program: it stands beside the folder this suite was built in.
fn program() -> Command {
    let suite = env::current_exe().unwrap_or_default();
    let beside = suite.parent().and_then(Path::parent);
    let built = beside.unwrap_or(Path::new(KEPT)).join(name());
    Command::new(built.with_extension(env::consts::EXE_EXTENSION))
}

/// An empty folder for one case.
fn scratch(case: &str) -> io::Result<PathBuf> {
    let around = env::temp_dir().join(case);
    fs::create_dir_all(&around)?;
    fs::remove_dir_all(&around)?;
    Ok(around)
}

fn flag(place: usize) -> &'static str {
    FLAGS.split_whitespace().nth(place).unwrap_or_default()
}

fn kept(relative: &str) -> PathBuf {
    Path::new(KEPT).join(relative)
}

/// The material and the machine the one preset is for.
fn named() -> (&'static str, &'static str) {
    let name = WRITTEN.split(SIZE).next().unwrap_or_default();
    let (material, machine) = name.split_once(FOR).unwrap_or_default();
    (material.trim(), machine.trim())
}

/// Copies a folder and everything under it.
fn copied(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let mut entries = fs::read_dir(from)?.flatten().map(|entry| entry.path());
    let placed = |source: PathBuf| {
        let target = to.join(source.file_name().unwrap_or_default());
        match source.is_dir() {
            true => copied(&source, &target),
            false => fs::copy(&source, &target).map(drop),
        }
    };
    entries.try_for_each(placed)
}

/// A Studio folder with the one machine set up.
fn studio(around: &Path) -> io::Result<PathBuf> {
    let (studio, machine) = (around.join("studio-folder"), named().1);
    let library = STUDIO_PROFILES
        .rsplit(BETWEEN_WORDS)
        .next()
        .unwrap_or_default();
    copied(&kept(STUDIO_PROFILES), &studio.join(library))?;
    let machines = format!(r#"{{"models":[{{"model":"{machine}","nozzle_diameter":"0.4"}}]}}"#);
    fs::write(studio.join("BambuStudio.conf"), machines)?;
    Ok(studio)
}

/// A vendor folder offering the one filament for that machine.
fn vendor(around: &Path) -> io::Result<PathBuf> {
    let (vendor, (material, machine)) = (around.join("vendor-folder"), named());
    let stored = vendor.join(STORED_AS);
    let kind = stored.extension().unwrap_or_default().to_os_string();
    fs::create_dir_all(stored.parent().unwrap_or(&vendor))?;
    let printers = format!(r#"[{{"fullName":"{machine}{SIZE}"}}]"#);
    let offer = format!(
        r#"{{"material":"{material}","slicer":"BambuStudio","path":"{STORED_AS}","compatiblePrinters":{printers}}}"#
    );
    fs::write(
        vendor.join(INDEX).with_extension(kind),
        format!(r#"{{"presets":[{offer}]}}"#),
    )?;
    fs::copy(kept(VENDOR_PRESET), stored)?;
    Ok(vendor)
}

#[path = "command_contract/dry.rs"]
mod dry;

type Held = (String, Vec<u8>);

/// Runs the program in plain mode, asking for the one filament. Answers the
/// Studio folder's files before, what the program said, and the files after.
fn asked(case: &str, more: &[&str]) -> io::Result<(Vec<Held>, Output, Vec<Held>)> {
    let around = scratch(case)?;
    let (studio, vendor) = (studio(&around)?, vendor(&around)?);
    let (before, mut command) = (files(&studio), program());
    command.arg(flag(PLAIN)).arg(flag(STUDIO_DIR)).arg(&studio);
    command.arg(flag(CATALOGUE_DIR)).arg(&vendor);
    let ended = command.args([flag(ADD), named().0]).args(more).output();
    ended.map(|ended| (before, ended, files(&studio)))
}

fn said(ended: &Output) -> String {
    String::from_utf8_lossy(&ended.stdout).into_owned()
}

/// Every file under a folder, by its name, with its bytes.
fn files(under: &Path) -> Vec<Held> {
    let entries = fs::read_dir(under).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path());
    let held = |path: &PathBuf| {
        let name = path.file_name()?.to_string_lossy().into_owned();
        fs::read(path).ok().map(|bytes| (name, bytes))
    };
    let inside = |path: PathBuf| match path.is_dir() {
        true => files(&path),
        false => held(&path).into_iter().collect(),
    };
    let mut names: Vec<Held> = paths.flat_map(inside).collect();
    names.sort();
    names
}

// contract: CMD-1, CMD-2, CMD-4
#[test]
fn the_flags_choose_and_yes_applies() -> io::Result<()> {
    let (_, ended, after) = asked("the-flags-choose-and-yes-applies", &[flag(YES)])?;

    let said = said(&ended);
    let measured = |line: &str| MEASURED.split('|').all(|part| line.contains(part));
    assert!(ended.status.success(), "the run ended well: {said}");
    assert!(said.lines().any(|line| line == ADDITION));
    assert!(said.lines().any(measured));
    assert!(after.iter().any(|(name, _)| name == WRITTEN));
    Ok(())
}

// contract: CMD-3
#[test]
fn without_yes_the_plan_is_printed_and_nothing_is_written() -> io::Result<()> {
    let (before, ended, after) = asked("without-yes-nothing-is-written", &[])?;

    assert!(said(&ended).lines().any(|line| line == ADDITION));
    assert_eq!(after, before);
    Ok(())
}

// contract: CMD-5
#[test]
fn the_version_and_every_flag_are_named() -> io::Result<()> {
    let run = |place: usize| program().arg(flag(place)).output();

    let (version, help) = (run(VERSION)?, run(HELP)?);

    let version = said(&version);
    let numbered = |rest: &str| {
        rest.trim()
            .split(BETWEEN_NUMBERS)
            .all(|part| part.parse::<u32>().is_ok())
    };
    let help = said(&help);
    let unnamed = |flag: &&str| !help.contains(*flag);
    assert!(version.strip_prefix(name()).is_some_and(numbered));
    assert_eq!(FLAGS.split_whitespace().filter(unnamed).count(), usize::MIN);
    Ok(())
}
