//! The audit file of one run, as the run's recorder: one line of JSON for
//! each record, appended in the order kept, in a file of the run's own
//! under the folder the system keeps a user's data in. What the tool
//! installed is read from the record it keeps in a Studio's data folder,
//! so it outlives any one run. A line states the call and nothing of the
//! person: no account, no host, no name outside a path.

use std::cell::Cell;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bamboozle_preset::json_row;
use bamboozle_run::{Answer, PastRun, Record, Recorder, Refusal, Studio};

use crate::data_dir::studio_data_dir;
use crate::past::past;
use crate::record::InstallRecord;

/// The tool's folder of audits beside Studio's own folder, and what an
/// audit file's name ends with.
const AUDITS: &str = "bamboozle-audits";
const LINES: &str = "jsonl";
/// The fields of a line, in the order written.
const FIELDS: &str = "sequence time port operation strategy micros bytes outcome reason \
    source destination read written created changed removed";
/// How a call that failed and one that answered are each said.
pub(crate) const OUTCOMES: [&str; 2] = ["failed", "answered"];
/// What a record that could not be kept is refused as.
const NOT_KEPT: &str = "the audit could not be kept at";
const ONE_MORE: u64 = 1;
const LINE_END: char = '\n';

/// The audit of one run, kept as one file of lines.
/// Contract: docs/contracts/recorder.md
pub struct AuditFile {
    file: PathBuf,
    installs: PathBuf,
    kept: Cell<u64>,
}

impl AuditFile {
    /// The audit of the run begun at this moment, where the named system
    /// keeps a user's data; on a system nobody placed, no file can be kept.
    pub fn on(system: &str, variable: &dyn Fn(&str) -> Option<String>, begun: u64) -> Self {
        let studios = studio_data_dir(system, variable);
        let users = studios.as_deref().and_then(Path::parent);
        let audits = users.map(|users| users.join(AUDITS));
        let file = audits.map(|audits| audits.join(format!("{begun}.{LINES}")));
        let (file, installs) = (file.unwrap_or_default(), PathBuf::new());
        let kept = Cell::new(u64::MIN);
        Self {
            file,
            installs,
            kept,
        }
    }

    /// The same audit, reading what the tool installed from this file of
    /// a Studio's data folder.
    pub fn noting(self, installs: &Path) -> Self {
        let installs = installs.to_path_buf();
        Self { installs, ..self }
    }

    /// One record as its line: its place in the run, the time it is kept,
    /// and every field it carries.
    fn line(&self, record: &Record) -> String {
        let sequence = self.kept.get().saturating_add(ONE_MORE).to_string();
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let time = now.map(|since| since.as_secs()).unwrap_or_default();
        let (time, micros) = (time.to_string(), record.micros.to_string());
        let bytes = record.bytes.to_string();
        let outcome = OUTCOMES[usize::from(record.answered)];
        let reason = record.reason.as_deref().unwrap_or_default();
        let called = [record.port, record.operation, record.strategy];
        let measured = [micros.as_str(), bytes.as_str(), outcome, reason];
        let placed = [sequence.as_str(), time.as_str()];
        let touched = touched(record);
        let touched = touched.iter().map(String::as_str);
        let values = placed.into_iter().chain(called).chain(measured);
        let values = values.chain(touched);
        let fields: Vec<(&str, &str)> = FIELDS.split_whitespace().zip(values).collect();
        let mut line = json_row(&fields);
        line.push(LINE_END);
        line
    }

    /// Appends one line to the file, making its folder first.
    fn appended(&self, line: &str) -> io::Result<()> {
        let folder = self.file.parent();
        folder.map_or(Ok(()), fs::create_dir_all)?;
        let mut options = OpenOptions::new();
        let mut file = options.create(true).append(true).open(&self.file)?;
        file.write_all(line.as_bytes())
    }
}

/// What a record says its call touched, in the order of a line's last
/// fields: where the bytes came from and went, how many were read and how
/// many written, and the files created, changed and removed.
fn touched(record: &Record) -> Vec<String> {
    let listed = |files: &Vec<PathBuf>| {
        let shown = files.iter().map(|file| file.display().to_string());
        shown.collect::<Vec<String>>().join(&LINE_END.to_string())
    };
    let read = record.bytes.saturating_sub(record.written);
    let ends = [record.source.clone(), record.destination.clone()];
    let moved = [read.to_string(), record.written.to_string()];
    let files = &record.files;
    let files = [&files.created, &files.changed, &files.removed].map(listed);
    ends.into_iter().chain(moved).chain(files).collect()
}

impl Recorder for AuditFile {
    fn keep(&self, record: &Record) -> Result<(), Refusal> {
        let appended = self.appended(&self.line(record));
        let next = self.kept.get().saturating_add(ONE_MORE);
        let counted = appended.map(|()| self.kept.set(next));
        let place = self.file.display();
        let reason = counted.map_err(|error| format!("{NOT_KEPT} {place}: {error}"));
        let way_on = None;
        reason.map_err(|reason| Refusal { reason, way_on })
    }
    fn path(&self) -> PathBuf {
        self.file.clone()
    }
    fn installed(&self, studio: &Studio) -> Answer<Vec<String>> {
        let file = studio.data.join(&self.installs);
        let read = fs::metadata(&file).map(|record| record.len());
        Ok((InstallRecord::at(&file).names(), read.unwrap_or_default()))
    }
    fn past(&self) -> Answer<Vec<PastRun>> {
        Ok(past(&self.file))
    }
}
