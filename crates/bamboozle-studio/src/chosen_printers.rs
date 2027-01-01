//! The locator over the installed one that knows every printer, and which of
//! them the person chose. Each call reads the choice afresh: linear in the
//! printers, times the lines of the choice.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use bamboozle_run::{Answer, Printer, Refusal, Studio, StudioLocator};

use crate::locator::InstalledStudio;
use crate::printers::shipped_printers;

/// What stands before a printer in the file, by whether it was left out or
/// chosen; a printer nobody turned is not in it.
const SAID: [&str; 2] = ["- ", "+ "];
const NOT_KEPT: &str = "the choice of printers could not be kept in";

/// The printers a person chose, over the Studio installed.
/// Contract: docs/contracts/studio-locator.md
pub struct ChosenPrinters {
    own: InstalledStudio,
    system: PathBuf,
    kept: PathBuf,
    named: Vec<String>,
}

impl ChosenPrinters {
    /// Over this Studio, whose shipped profiles are in `system`, the choice
    /// kept in the file `kept`.
    pub fn keeping(own: InstalledStudio, system: &Path, kept: &Path) -> Self {
        let (system, kept) = (system.to_path_buf(), kept.to_path_buf());
        let named = Vec::new();
        Self {
            own,
            system,
            kept,
            named,
        }
    }

    /// The same locator, these printers chosen besides, for as long as it
    /// lives.
    pub fn also(self, named: Vec<String>) -> Self {
        Self { named, ..self }
    }

    /// The printers set up in Studio, whoever chose what.
    pub fn set_up(&self, studio: &Studio) -> Answer<Vec<Printer>> {
        self.own.printers(studio)
    }

    /// Every printer there is: those set up, then the others Studio ships.
    pub fn every(&self, studio: &Studio) -> Answer<Vec<Printer>> {
        let (mut every, read) = self.set_up(studio)?;
        let (shipped, more) = shipped_printers(&self.system);
        let known: Vec<String> = every.iter().map(|one| one.name.clone()).collect();
        let others = shipped.into_iter();
        every.extend(others.filter(|one| !known.contains(&one.name)));
        Ok((every, read + more))
    }

    /// Chooses this printer, or leaves it out when it was chosen.
    pub fn turn(&self, studio: &Studio, name: &str) -> Result<(), Refusal> {
        let (chosen, _) = self.printers(studio)?;
        let was = chosen.iter().any(|one| one.name == name);
        let said = self.said();
        let of_it = SAID.map(|mark| [mark, name].concat());
        let others = said
            .lines()
            .filter(|line| of_it.iter().all(|own| own != line));
        let now = of_it[usize::from(!was)].as_str();
        let lines: Vec<&str> = others.chain([now]).collect();
        self.keep(&lines.join("\n")).map_err(|cause| {
            let reason = format!("{NOT_KEPT} {}: {cause}", self.kept.display());
            let way_on = None;
            Refusal { reason, way_on }
        })
    }

    fn keep(&self, lines: &str) -> io::Result<()> {
        let folder = self.kept.parent().unwrap_or(&self.kept);
        fs::create_dir_all(folder)?;
        fs::write(&self.kept, lines)
    }

    /// Whether a printer is chosen: named for this run, or as the file says.
    fn stands(&self, said: &str, (one, set_up): (&Printer, bool)) -> bool {
        self.named.contains(&one.name) || chosen(said, one, set_up)
    }

    /// What the file says; one that is absent says nothing.
    fn said(&self) -> String {
        fs::read_to_string(&self.kept).unwrap_or_default()
    }
}

impl StudioLocator for ChosenPrinters {
    fn find(&self) -> Answer<Studio> {
        self.own.find()
    }
    fn printers(&self, studio: &Studio) -> Answer<Vec<Printer>> {
        let (set_up, _) = self.set_up(studio)?;
        let (mut every, read) = self.every(studio)?;
        let said = self.said();
        every.retain(|one| self.stands(&said, (one, set_up.contains(one))));
        Ok((every, read))
    }
    fn is_running(&self) -> Answer<bool> {
        self.own.is_running()
    }
}

/// Whether a printer is chosen: as the file says, else when it is set up.
fn chosen(said: &str, one: &Printer, set_up: bool) -> bool {
    let [left_out, added] = SAID;
    says(said, (added, one)) || set_up && !says(said, (left_out, one))
}

/// Whether the file has this printer under this mark.
fn says(said: &str, (mark, one): (&str, &Printer)) -> bool {
    let named = Some(one.name.as_str());
    said.lines().any(|line| line.strip_prefix(mark) == named)
}
