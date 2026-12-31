//! What the runs before this one did, read back from the audits beside its
//! own. Linear in the lines kept: each file is read once.

use std::fs;
use std::path::{Path, PathBuf};

use bamboozle_preset::{json_text, PRESET_EXTENSION};
use bamboozle_run::PastRun;

use crate::recorder::OUTCOMES;
use crate::writer_dry::DryRun;

/// The port whose calls write filaments.
const WRITER: &str = "writer";
/// The fields of a line read here.
const PORT: &str = "port";
const STRATEGY: &str = "strategy";
const OUTCOME: &str = "outcome";
const REASON: &str = "reason";
const CREATED: &str = "created";
const REMOVED: &str = "removed";

/// The runs whose audits stand beside this one's and changed something,
/// newest first, and how many bytes were read to tell.
pub(crate) fn past(own: &Path) -> (Vec<PastRun>, u64) {
    let folder = own.parent().map(fs::read_dir);
    let entries = folder.into_iter().flatten().flatten().flatten();
    let files = entries.map(|entry| entry.path()).filter(|file| file != own);
    let read = files.filter_map(|file| begun(&file).zip(fs::read_to_string(&file).ok()));
    let read: Vec<(u64, String)> = read.collect();
    let bytes = read.iter().map(|(_, text)| text.len()).sum::<usize>();
    let runs = read.iter().map(|(begun, text)| run(*begun, text));
    let mut runs: Vec<PastRun> = runs.filter(changed).collect();
    runs.sort_by_key(|run| std::cmp::Reverse(run.begun));
    (runs, u64::try_from(bytes).unwrap_or(u64::MAX))
}

/// The moment a run began, which its file is named by.
fn begun(file: &Path) -> Option<u64> {
    file.file_stem()?.to_str()?.parse().ok()
}

fn changed(run: &PastRun) -> bool {
    let did = [&run.added, &run.removed, &run.failed];
    did.iter().any(|names| !names.is_empty())
}

/// What one line of an audit states at a field; nothing reads as empty.
fn field(line: &str, name: &str) -> String {
    json_text(line.as_bytes(), name).unwrap_or_default()
}

/// Whether a line is of a write that was no dry run's.
fn wrote(line: &&str) -> bool {
    let writes = field(line, PORT) == WRITER;
    writes && field(line, STRATEGY) != DryRun::NAME
}

/// What one run did, from the lines of its audit that wrote a filament.
fn run(begun: u64, text: &str) -> PastRun {
    let lines: Vec<&str> = text.lines().filter(wrote).collect();
    let named = |name: &str| {
        let listed = lines.iter().flat_map(|line| names(&field(line, name)));
        listed.collect()
    };
    let failed = OUTCOMES[usize::from(false)];
    let refused = lines.iter().filter(|line| field(line, OUTCOME) == failed);
    PastRun {
        begun,
        added: named(CREATED),
        removed: named(REMOVED),
        failed: refused.map(|line| field(line, REASON)).collect(),
    }
}

/// The filaments whose preset files are listed, one path a line.
fn names(files: &str) -> Vec<String> {
    let files = files.lines().map(PathBuf::from);
    let presets = files.filter(|file| file.extension().is_some_and(|end| end == PRESET_EXTENSION));
    let named = presets.filter_map(|file| Some(file.file_stem()?.to_str()?.to_string()));
    named.collect()
}
