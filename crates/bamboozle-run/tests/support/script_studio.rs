use std::path::PathBuf;

use bamboozle_run::{Answer, Change, Files, PastRun, Plan, PresetWriter, Record, Recorder};
use bamboozle_run::{Refusal, Studio};

use super::script::{refusal, Script, FOLDER, NO_AUDIT, NO_BYTES};
use super::script_face::RETRY;

pub const APPLY: &str = "writer.apply";
pub const VERIFY: &str = "writer.verify";
pub const INSTALLED: &str = "recorder.installed";
pub const NO_VERIFY: &str = "the stand-in writer could not check its work";
pub const WRITE_FAILED: &str = "the stand-in writer could not write this preset";

/// The name a change goes by: the preset it adds or removes.
pub fn change_name(change: &Change) -> &str {
    match change {
        Change::Add(preset) => &preset.name,
        Change::Remove(name) => name,
    }
}

impl Script {
    fn fails(&self, change: &Change) -> bool {
        let mended = self.said().iter().any(|call| call == RETRY);
        let named = self.failing.iter().any(|name| name == change_name(change));
        named && !mended
    }
}

impl PresetWriter for Script {
    fn apply(&self, _studio: &Studio, change: &Change) -> Answer<Files> {
        self.note(APPLY);
        self.note(change_name(change));
        if self.fails(change) {
            return Err(refusal(WRITE_FAILED));
        }
        let name = change_name(change);
        let placed = Files {
            created: vec![PathBuf::from(FOLDER).join(name)],
            ..Files::default()
        };
        Ok((placed, name.len() as u64))
    }
    fn verify(&self, _studio: &Studio, plan: &Plan) -> Answer<Vec<bool>> {
        self.note(VERIFY);
        if self.no_verify {
            return Err(refusal(NO_VERIFY));
        }
        let gone = |change: &Change| self.lost.iter().any(|name| name == change_name(change));
        let held = plan
            .changes
            .iter()
            .map(|change| !self.fails(change) && !gone(change));
        Ok((held.collect(), NO_BYTES))
    }
}

impl Recorder for Script {
    fn keep(&self, record: &Record) -> Result<(), Refusal> {
        if self.no_audit {
            return Err(refusal(NO_AUDIT));
        }
        self.kept.borrow_mut().push(record.clone());
        Ok(())
    }
    fn path(&self) -> PathBuf {
        PathBuf::from(FOLDER)
    }
    fn installed(&self, _studio: &Studio) -> Answer<Vec<String>> {
        self.note(INSTALLED);
        Ok((self.installed.clone(), NO_BYTES))
    }
    fn past(&self) -> Answer<Vec<PastRun>> {
        Ok((Vec::new(), NO_BYTES))
    }
}
