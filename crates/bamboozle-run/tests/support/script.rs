use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;

use bamboozle_run::{
    run, Answer, Catalogue, Clock, Maker, Offer, Outcome, Ports, Printer, Record, Refusal, Studio,
    StudioLocator, Task, Tick, Verdict,
};

use super::script_face::RETRY;

pub const NO_STUDIO: &str = "the stand-in locator found no Studio";
pub const FIND: &str = "locator.find";
pub const PRINTERS: &str = "locator.printers";
pub const IS_RUNNING: &str = "locator.is_running";
pub const FOLDER: &str = "stand-in-studio";
pub const NO_BYTES: u64 = 0;
pub const STRATEGY: &str = "stand-in";
pub const NO_AUDIT: &str = "the stand-in recorder could not keep the record";
/// The ports the stand-in names its strategy for.
const PORTS: &str = "locator acquisition catalogue recorder writer";
/// How far the stand-in clock moves each time it is read.
pub const STEP: u128 = 7;

/// One scripted world: what each port answers when the run asks, and a log
/// of what the run asked, in order.
#[derive(Default)]
pub struct Script {
    /// Whether the locator finds no Studio.
    pub no_studio: bool,
    /// The printers the user has set up.
    pub printers: Vec<Printer>,
    /// How many more vendors there are, each just like the first.
    pub beside: usize,
    /// Whether each package asked for is missing, in order; none left means
    /// it is there.
    pub missing: RefCell<VecDeque<bool>>,
    /// What each stand-in vendor offers.
    pub offers: Vec<Offer>,
    /// The presets this tool installed before the run.
    pub installed: Vec<String>,
    /// Which vendors the person answers each time they are asked what to do,
    /// or that they leave; none left means every vendor.
    pub asks: RefCell<VecDeque<Option<Vec<usize>>>>,
    /// The vendors the person was last asked about.
    pub makers: RefCell<Vec<Maker>>,
    /// Whether the person goes back instead of ticking; none left means no.
    pub backs: RefCell<VecDeque<bool>>,
    /// What the person ticks each time they are asked; none left means leave.
    pub choices: RefCell<VecDeque<Vec<Tick>>>,
    /// What the person names to be removed, each time, before any tick.
    pub gone: RefCell<VecDeque<Vec<String>>>,
    /// What the person says to each plan; none left means quit.
    pub verdicts: RefCell<VecDeque<Verdict>>,
    /// What the person says to each failure shown; none left means no. A
    /// missing Studio is there once the person has been asked.
    pub retries: RefCell<VecDeque<bool>>,
    /// Whether the person stops the work, after each change; none left means no.
    pub stops: RefCell<VecDeque<bool>>,
    /// Whether Studio runs, each time the run asks; none left means closed.
    pub running: RefCell<VecDeque<bool>>,
    /// The presets written and then not found.
    pub lost: Vec<String>,
    /// Whether the writer refuses to check what it wrote.
    pub no_verify: bool,
    /// The presets the vendor refuses.
    pub no_presets: Vec<String>,
    /// The presets whose writing fails.
    pub failing: Vec<String>,
    /// Every call the run made, in order.
    pub calls: RefCell<Vec<String>>,
    /// Every record the run asked the recorder to keep, in order.
    pub kept: RefCell<Vec<Record>>,
    /// Whether the recorder cannot keep a record.
    pub no_audit: bool,
    /// How many calls had been logged when each record was shown.
    pub shown_after: RefCell<Vec<usize>>,
    /// Every record the run showed the person, in order.
    pub shown: RefCell<Vec<Record>>,
    /// The last time the clock answered.
    pub time: Cell<u128>,
}

impl Script {
    /// Runs the task with this script playing every port.
    pub fn run(&self, task: &Task) -> Outcome {
        let mut vendors: Vec<&dyn Catalogue> = vec![self];
        vendors.extend((usize::MIN..self.beside).map(|_| self as &dyn Catalogue));
        let named = PORTS.split_whitespace().map(|port| (port, STRATEGY));
        let strategies: Vec<_> = named.collect();
        let ports = Ports {
            strategies: &strategies,
            locator: self,
            catalogues: &vendors,
            acquisition: self,
            writer: self,
            recorder: self,
            face: self,
            clock: self,
        };
        run(task, &ports)
    }

    /// Writes one call into the log.
    pub fn note(&self, call: &str) {
        self.calls.borrow_mut().push(call.to_string());
    }

    /// Every call the run made so far.
    pub fn said(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

/// A refusal with this reason and no way on.
pub fn refusal(reason: &str) -> Refusal {
    Refusal {
        reason: reason.to_string(),
        way_on: None,
    }
}

impl StudioLocator for Script {
    fn find(&self) -> Answer<Studio> {
        self.note(FIND);
        let asked = self.said().iter().any(|call| call == RETRY);
        if self.no_studio && !asked {
            return Err(refusal(NO_STUDIO));
        }
        let studio = Studio {
            data: PathBuf::from(FOLDER),
            filaments: PathBuf::from(FOLDER),
        };
        Ok((studio, NO_BYTES))
    }
    fn printers(&self, _studio: &Studio) -> Answer<Vec<Printer>> {
        self.note(PRINTERS);
        Ok((self.printers.clone(), NO_BYTES))
    }
    fn is_running(&self) -> Answer<bool> {
        self.note(IS_RUNNING);
        let runs = self.running.borrow_mut().pop_front().unwrap_or(false);
        Ok((runs, NO_BYTES))
    }
}

impl Clock for Script {
    fn now(&self) -> u128 {
        self.time.set(self.time.get() + STEP);
        self.time.get()
    }
}
