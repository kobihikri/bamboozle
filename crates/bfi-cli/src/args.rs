//! The command line read into what was asked for.

use bfi_studio::FILAMENT_KIND as FILAMENT;
use std::path::PathBuf;

/// The words of the one command this binary answers.
const IMPORT: &str = "import";
const STUDIO_DIR_FLAG: &str = "--studio-dir";
const SYSTEM_DIR_FLAG: &str = "--system-dir";
const DRY_RUN_FLAG: &str = "--dry-run";
const JOURNAL_FLAG: &str = "--journal";
/// The flags that are followed by a value.
const VALUED_FLAGS: &[&str] = &[STUDIO_DIR_FLAG, SYSTEM_DIR_FLAG, JOURNAL_FLAG];
/// A valued flag and its value are two words.
const PAIR_WORDS: usize = 2;
/// Where Studio keeps its system profiles under its data directory.
const SYSTEM_FOLDER: &str = "system";

/// One import, as the command line asked for it.
pub struct Asked {
    pub bundle: PathBuf,
    pub studio_dir: PathBuf,
    pub system_dir: PathBuf,
    pub dry_run: bool,
    pub journal: Option<PathBuf>,
}

/// The import the words ask for, or nothing when they ask for no command
/// this binary knows.
pub fn parse(words: &[&str]) -> Option<Asked> {
    let [IMPORT, FILAMENT, bundle, flags @ ..] = words else {
        return None;
    };
    let dry_run = flags.contains(&DRY_RUN_FLAG);
    let valued = flags.iter().filter(|word| **word != DRY_RUN_FLAG);
    let pairs = paired(&valued.copied().collect::<Vec<&str>>())?;
    let studio_dir = PathBuf::from(value(&pairs, STUDIO_DIR_FLAG)?);
    let stated = value(&pairs, SYSTEM_DIR_FLAG).map(PathBuf::from);
    let system_dir = stated.unwrap_or_else(|| studio_dir.join(SYSTEM_FOLDER));
    let journal = value(&pairs, JOURNAL_FLAG).map(PathBuf::from);
    let bundle = PathBuf::from(bundle);
    Some(Asked {
        bundle,
        studio_dir,
        system_dir,
        dry_run,
        journal,
    })
}

/// Each valued flag beside its value, or nothing when a word is no flag
/// this command knows or a flag lacks its value.
fn paired<'a>(valued: &[&'a str]) -> Option<Vec<(&'a str, &'a str)>> {
    let pairs = valued.chunks(PAIR_WORDS).map(|pair| match pair {
        [flag, value] if VALUED_FLAGS.contains(flag) => Some((*flag, *value)),
        _ => None,
    });
    pairs.collect()
}

fn value<'a>(pairs: &[(&'a str, &'a str)], flag: &str) -> Option<&'a str> {
    let found = pairs.iter().find(|(named, _)| *named == flag);
    found.map(|(_, value)| *value)
}
