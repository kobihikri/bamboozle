//! The installed Bambu Studio of one system, as the run's locator.

use std::fs;
use std::path::{Path, PathBuf};

use bamboozle_run::{Answer, Printer, Refusal, Studio, StudioLocator};

use crate::data_dir::studio_data_dir;
use crate::locate::{user_filament_dir, CONFIGURATION};
use crate::printers::configured_printers;
use crate::process::StudioProcess;

const NO_STUDIO: &str = "no Studio: Bambu Studio keeps no data folder at";
const WAY_ON: &str = "open Bambu Studio once so it makes its folder, then run this again";
const NOTHING: u64 = 0;
const BETWEEN_WORDS: &str = " ";

/// The Bambu Studio installed on one system.
/// Contract: docs/contracts/studio-locator.md
pub struct InstalledStudio {
    data: PathBuf,
    process: Option<Box<dyn StudioProcess>>,
}

impl InstalledStudio {
    /// Studio as the named system keeps it, its data folder placed through
    /// the system's variables and its program asked through `process`.
    pub fn on(
        system: &str,
        variable: &dyn Fn(&str) -> Option<String>,
        process: Box<dyn StudioProcess>,
    ) -> Self {
        let data = studio_data_dir(system, variable).unwrap_or_default();
        let process = Some(process);
        Self { data, process }
    }

    /// Studio kept in the folder named, which no program is known to run.
    pub fn at(data: &Path) -> Self {
        let (data, process) = (data.to_path_buf(), None);
        Self { data, process }
    }
}

/// Studio's settings file in a data folder; one that is absent reads as empty.
fn settings(data: &Path) -> Vec<u8> {
    fs::read(data.join(CONFIGURATION)).unwrap_or_default()
}

fn weight(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len()).unwrap_or(u64::MAX)
}

/// The printers so far, with one more printer preset taken in: its nozzle
/// size joins the printer already listed under its name, or opens a new one.
fn grouped(mut printers: Vec<Printer>, sized: &str) -> Vec<Printer> {
    let mut words: Vec<&str> = sized.split(BETWEEN_WORDS).collect();
    let (_, size) = (words.pop(), words.pop().unwrap_or_default());
    let (name, nozzles) = (words.join(BETWEEN_WORDS), vec![size.to_string()]);
    match printers.iter_mut().find(|known| known.name == name) {
        Some(known) => known.nozzles.extend(nozzles),
        None => printers.push(Printer { name, nozzles }),
    }
    printers
}

impl StudioLocator for InstalledStudio {
    fn find(&self) -> Answer<Studio> {
        if !self.data.is_dir() {
            let reason = format!("{NO_STUDIO} {}", self.data.display());
            let way_on = Some(WAY_ON.to_string());
            return Err(Refusal { reason, way_on });
        }
        let studio = Studio {
            data: self.data.clone(),
            filaments: user_filament_dir(&self.data),
        };
        Ok((studio, weight(&settings(&self.data))))
    }
    fn printers(&self, studio: &Studio) -> Answer<Vec<Printer>> {
        let settings = settings(&studio.data);
        let sized = configured_printers(&settings);
        let take = |printers, sized: &String| grouped(printers, sized);
        Ok((sized.iter().fold(Vec::new(), take), weight(&settings)))
    }
    fn is_running(&self) -> Answer<bool> {
        let running = self
            .process
            .as_ref()
            .is_some_and(|process| process.running());
        Ok((running, NOTHING))
    }
}
