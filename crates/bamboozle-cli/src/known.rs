use bamboozle_run::{PastRun, Printer};

/// What is known of Bambu Studio and of the runs before, for the pages.
/// Contract: docs/contracts/pages.md
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// Whether Studio runs now; nothing when none was found.
    pub studio: Option<bool>,
    /// The printers the person has set up in it.
    pub printers: Vec<Printer>,
    /// The filaments bamboozle added to it.
    pub installed: Vec<String>,
    /// What the runs before did, newest first.
    pub runs: Vec<PastRun>,
    /// This moment, in seconds since 1970.
    pub now: u64,
}
