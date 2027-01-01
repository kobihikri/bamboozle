use bamboozle_run::{PastRun, Printer};

/// What is known of Bambu Studio and of the runs before, for the pages.
/// Contract: docs/contracts/pages.md
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// Whether Studio runs now; nothing when none was found.
    pub studio: Option<bool>,
    /// The printers chosen, which filaments are offered for.
    pub printers: Vec<Printer>,
    /// Every printer there is, those set up in Studio first.
    pub every: Vec<Printer>,
    /// The names of those set up in it.
    pub set_up: Vec<String>,
    /// The filaments bamboozle added to it.
    pub installed: Vec<String>,
    /// What the runs before did, newest first.
    pub runs: Vec<PastRun>,
    /// Each manufacturer whose list was retrieved, with when, in seconds
    /// since 1970.
    pub lists: Vec<(String, u64)>,
    /// Each manufacturer whose files somebody else published, with who did.
    pub gathered: Vec<(String, String)>,
    /// This moment, in seconds since 1970.
    pub now: u64,
}
