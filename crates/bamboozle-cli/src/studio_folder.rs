//! One Bambu Studio data folder, as the run's locator, writer and recorder.

use std::env;
use std::fs;
use std::path::PathBuf;

use bamboozle_preset::PRESET_EXTENSION;
use bamboozle_run::{Answer, Change, Files, Plan, PresetWriter, Printer, Record, Recorder};
use bamboozle_run::{Refusal, Studio, StudioLocator};
use bamboozle_studio::{configured_printers, removed, user_filament_dir, InstallRecord};
use bamboozle_studio::{ListedStudio, CONFIGURATION};

use crate::args::kept_by_this_system;
use crate::catalogue::catalogue_apply::{unattended, Choice};
use crate::catalogue::RECORD;
use crate::journal::JsonLines;
use crate::pipeline::{staged, StudioStages};
use crate::vendor_source::{refused, weight};

const NOTHING: u64 = 0;
const BETWEEN_WORDS: &str = " ";
/// What stands between a file's name and its kind.
const BEFORE_KIND: &str = ".";
/// What stands before the printer in a preset's name.
const FOR: char = '@';

/// The Studio data folder the run reads and writes.
pub struct StudioFolder {
    /// The folder.
    pub dir: PathBuf,
}

impl StudioFolder {
    fn record(&self) -> InstallRecord {
        InstallRecord::at(&self.dir.join(RECORD))
    }

    /// Writes one preset as the vendor stored it, for the printer its name
    /// carries, and notes it as installed by this tool.
    fn added(&self, name: &str, body: &str) -> Result<(), Refusal> {
        let opened = JsonLines::to(None).map_err(|cause| refused(&cause))?;
        let asked = unattended(&self.dir);
        let stages = StudioStages::of(&asked, &opened);
        let printer = name.split_once(FOR).map_or(name, |(_, printer)| printer);
        let reader = Choice {
            printers: vec![printer.to_string()],
        };
        let written = staged(&stages, false, (&reader, body.as_bytes()));
        written.map_err(|cause| refused(&cause))?;
        self.record().noting(name).map_err(|cause| refused(&cause))
    }
}

/// A printer set up in Studio, from its name followed by a nozzle size and
/// the word that names the size.
fn printer(sized: &str) -> Printer {
    let mut words: Vec<&str> = sized.split(BETWEEN_WORDS).collect();
    let (_, nozzle) = (words.pop(), words.pop().unwrap_or_default());
    Printer {
        name: words.join(BETWEEN_WORDS),
        nozzles: vec![nozzle.to_string()],
    }
}

impl StudioLocator for StudioFolder {
    fn find(&self) -> Answer<Studio> {
        let studio = Studio {
            data: self.dir.clone(),
            filaments: user_filament_dir(&self.dir),
        };
        Ok((studio, NOTHING))
    }
    fn printers(&self, _studio: &Studio) -> Answer<Vec<Printer>> {
        let settings = fs::read(self.dir.join(CONFIGURATION)).unwrap_or_default();
        let set_up = configured_printers(&settings);
        Ok((
            set_up.iter().map(|sized| printer(sized)).collect(),
            weight(&settings),
        ))
    }
    fn is_running(&self) -> Answer<bool> {
        let own = kept_by_this_system().is_some_and(|own| own == self.dir);
        Ok((own && ListedStudio::on(env::consts::OS).running(), NOTHING))
    }
}

impl PresetWriter for StudioFolder {
    fn apply(&self, studio: &Studio, change: &Change) -> Answer<Files> {
        let done = match change {
            Change::Add(preset) => self.added(&preset.name, &preset.body),
            Change::Remove(name) => {
                let gone = removed(&studio.filaments, &self.record(), name);
                gone.map_err(|cause| refused(&cause))
            }
        };
        done.map(|()| (Files::default(), NOTHING))
    }
    fn verify(&self, studio: &Studio, plan: &Plan) -> Answer<Vec<bool>> {
        let stands = |name: &str| {
            let file = [name, PRESET_EXTENSION].join(BEFORE_KIND);
            let file = studio.filaments.join(file);
            file.exists()
        };
        let held = |change: &Change| match change {
            Change::Add(preset) => stands(&preset.name),
            Change::Remove(name) => !stands(name),
        };
        Ok((plan.changes.iter().map(held).collect(), NOTHING))
    }
}

impl Recorder for StudioFolder {
    fn keep(&self, _record: &Record) -> Result<(), Refusal> {
        Ok(())
    }
    fn path(&self) -> PathBuf {
        PathBuf::new()
    }
    fn installed(&self, _studio: &Studio) -> Answer<Vec<String>> {
        Ok((self.record().names(), NOTHING))
    }
}
