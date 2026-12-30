//! The stand-in every port of a run is played by in the run's contract suite.

use std::path::{Path, PathBuf};

use bamboozle_run::{
    run, Acquisition, Answer, Catalogue, Change, Clock, Face, Files, Licence, Offer, Outcome,
    Package, Plan, Ports, Preset, PresetWriter, Printer, Record, Recorder, Refusal, Studio,
    StudioLocator, Task, Tick, Verdict,
};

pub const NO_STUDIO: &str = "the stand-in locator found no Studio";
const NO_PRESET: &str = "the stand-in vendor publishes no preset";
const VENDOR: &str = "Stand-in Filaments";
const HOST: &str = "files.stand-in.example";
const PACKAGE_NAME: &str = "stand-in.zip";
const WHOSE: &str = "the stand-in manufacturer's own files";
const FOLDER: &str = "stand-in-studio";
const NO_BYTES: u64 = 0;
const NO_TIME: u128 = 0;

/// One scripted world: what each port answers when the run asks.
#[derive(Default)]
pub struct Script {
    /// Whether the locator finds no Studio.
    pub no_studio: bool,
}

impl Script {
    /// Runs the task with this script playing every port.
    pub fn run(&self, task: &Task) -> Outcome {
        let vendors: &[&dyn Catalogue] = &[self];
        let ports = Ports {
            locator: self,
            catalogues: vendors,
            acquisition: self,
            writer: self,
            recorder: self,
            face: self,
            clock: self,
        };
        run(task, &ports)
    }
}

fn refusal(reason: &str) -> Refusal {
    Refusal {
        reason: reason.to_string(),
        way_on: None,
    }
}

impl StudioLocator for Script {
    fn find(&self) -> Answer<Studio> {
        if self.no_studio {
            return Err(refusal(NO_STUDIO));
        }
        let studio = Studio {
            data: PathBuf::from(FOLDER),
            filaments: PathBuf::from(FOLDER),
        };
        Ok((studio, NO_BYTES))
    }
    fn printers(&self, _studio: &Studio) -> Answer<Vec<Printer>> {
        Ok((Vec::new(), NO_BYTES))
    }
    fn is_running(&self) -> Answer<bool> {
        Ok((false, NO_BYTES))
    }
}

impl Catalogue for Script {
    fn vendor(&self) -> &str {
        VENDOR
    }
    fn hosts(&self) -> Vec<String> {
        vec![HOST.to_string()]
    }
    fn licence(&self) -> Licence {
        Licence {
            name: VENDOR.to_string(),
            stated_at: HOST.to_string(),
        }
    }
    fn package_name(&self) -> &str {
        PACKAGE_NAME
    }
    fn page(&self) -> &str {
        HOST
    }
    fn offers(&self, _package: &Package, _printers: &[Printer]) -> Answer<Vec<Offer>> {
        Ok((Vec::new(), NO_BYTES))
    }
    fn preset(&self, _package: &Package, _wanted: (&Offer, &str)) -> Answer<Preset> {
        Err(refusal(NO_PRESET))
    }
}

impl Acquisition for Script {
    fn package(&self, _vendor: &dyn Catalogue) -> Answer<Package> {
        let package = Package {
            bytes: Vec::new(),
            source: HOST.to_string(),
        };
        Ok((package, NO_BYTES))
    }
    fn whose(&self, _vendor: &dyn Catalogue) -> String {
        WHOSE.to_string()
    }
}

impl PresetWriter for Script {
    fn apply(&self, _studio: &Studio, _change: &Change) -> Answer<Files> {
        Ok((Files::default(), NO_BYTES))
    }
    fn verify(&self, _studio: &Studio, _plan: &Plan) -> Answer<Vec<bool>> {
        Ok((Vec::new(), NO_BYTES))
    }
}

impl Recorder for Script {
    fn keep(&self, _record: &Record) -> Result<(), Refusal> {
        Ok(())
    }
    fn path(&self) -> PathBuf {
        PathBuf::from(FOLDER)
    }
    fn installed(&self, _studio: &Studio) -> Answer<Vec<String>> {
        Ok((Vec::new(), NO_BYTES))
    }
}

impl Face for Script {
    fn announce(&self, _hosts: &[String], _whose: &str) {}
    fn choose(&self, _offers: &[Offer], _installed: &[String]) -> Option<Vec<Tick>> {
        None
    }
    fn review(&self, _plan: &Plan, _folder: &Path) -> Verdict {
        Verdict::Quit
    }
    fn show(&self, _record: &Record) {}
    fn result(&self, _outcome: &Outcome) {}
}

impl Clock for Script {
    fn now(&self) -> u128 {
        NO_TIME
    }
}
