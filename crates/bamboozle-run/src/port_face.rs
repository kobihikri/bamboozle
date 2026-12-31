use std::path::Path;

use crate::chosen::Chosen;
use crate::maker::Maker;
use crate::offer::Offer;
use crate::outcome::Outcome;
use crate::plan::Plan;
use crate::record::Record;
use crate::verdict::Verdict;

/// How the run speaks to a person and hears them.
/// Contract: docs/contracts/face.md
pub trait Face {
    /// Asks what to do and whose filaments: the places of the vendors to do
    /// it with; none when the person leaves.
    fn ask(&self, makers: &[Maker]) -> Option<Vec<usize>>;
    /// Says which hosts will be contacted and whose files they are.
    fn announce(&self, hosts: &[String], whose: &str);
    /// The person's ticks, opening with what is installed already ticked, or
    /// that they went back or left.
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Chosen;
    /// Shows each change of the plan and the folder, and answers the verdict.
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict;
    /// Asks to have Bambu Studio closed: whether to look again, or to leave.
    fn close_studio(&self) -> bool;
    /// Whether the person asked to stop the work after the change in flight.
    fn stopped(&self) -> bool;
    /// Shows why a step failed: whether to try it again.
    fn retry(&self, reason: &str) -> bool;
    /// Shows one finished call as a sentence with its bytes and time.
    fn show(&self, record: &Record);
    /// Shows the counts, the failures with their reasons and the audit file.
    fn result(&self, outcome: &Outcome);
}
