//! The command line read into what was asked for.

use bamboozle_studio::studio_data_dir;
use bamboozle_studio::FILAMENT_KIND as FILAMENT;
use std::env;
use std::path::PathBuf;

/// The verbs this binary answers: the first writes, the second reads back.
const IMPORT: &str = "import";
const VERIFY: &str = "verify";
const VERBS: &[&str] = &[IMPORT, VERIFY];
const SYNCED_FLAG: &str = "--synced";
const REPLACE_FLAG: &str = "--replace";
const RESTART_FLAG: &str = "--restart";
/// Leave to write without asking whether Studio runs.
const UNCHECKED_FLAG: &str = "--skip-running-check";
/// The flags that stand alone.
const BARE_FLAGS: &[&str] = &[
    DRY_RUN_FLAG,
    SYNCED_FLAG,
    REPLACE_FLAG,
    RESTART_FLAG,
    UNCHECKED_FLAG,
];
pub const STUDIO_DIR_FLAG: &str = "--studio-dir";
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
    /// Whether a verification demands that the cloud assigned a setting id.
    pub synced: bool,
    /// Whether a custom filament that changed since its import is overwritten.
    pub replace: bool,
    /// Whether a running Studio may be quit before the write and reopened after.
    pub restart: bool,
    /// Whether the folder written is the one Studio on this system reads, and
    /// the write is to be held until that Studio is closed.
    pub live: bool,
    /// Whether what stands is to be verified instead of written.
    pub verify: bool,
}

/// The import the words ask for, or nothing when they ask for no command
/// this binary knows.
pub fn parse(words: &[&str]) -> Option<Asked> {
    let [verb, FILAMENT, bundle, flags @ ..] = words else {
        return None;
    };
    let known = VERBS.iter().position(|known| known == verb)?;
    let asked = flagged(bundle, flags)?;
    let verify = known != usize::MIN;
    Some(Asked { verify, ..asked })
}

/// What the words after the verb ask for, as an import would take them.
fn flagged(bundle: &str, flags: &[&str]) -> Option<Asked> {
    let bare = |flag: &str| flags.contains(&flag);
    let valued = flags.iter().filter(|word| !BARE_FLAGS.contains(word));
    let pairs = paired(&valued.copied().collect::<Vec<&str>>())?;
    let (studio_dir, own) = studio_folder(&pairs)?;
    let stated = value(&pairs, SYSTEM_DIR_FLAG).map(PathBuf::from);
    let system_dir = stated.unwrap_or_else(|| studio_dir.join(SYSTEM_FOLDER));
    let journal = value(&pairs, JOURNAL_FLAG).map(PathBuf::from);
    Some(Asked {
        bundle: PathBuf::from(bundle),
        studio_dir,
        system_dir,
        dry_run: bare(DRY_RUN_FLAG),
        journal,
        synced: bare(SYNCED_FLAG),
        replace: bare(REPLACE_FLAG),
        restart: bare(RESTART_FLAG),
        live: own && !bare(UNCHECKED_FLAG),
        verify: false,
    })
}

/// The Studio folder to write, named or else this system's own, and whether
/// it is this system's own: the one a running Studio reads.
fn studio_folder(pairs: &[(&str, &str)]) -> Option<(PathBuf, bool)> {
    let own = kept_by_this_system();
    let named = value(pairs, STUDIO_DIR_FLAG).map(PathBuf::from);
    let studio_dir = named.or_else(|| own.clone())?;
    let live = own.is_some_and(|own| own == studio_dir);
    Some((studio_dir, live))
}

/// Studio's data directory where this system keeps it for the user running
/// the command.
pub fn kept_by_this_system() -> Option<PathBuf> {
    studio_data_dir(env::consts::OS, &|name| env::var(name).ok())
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
