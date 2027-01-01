//! What is told of the work in words and figures: how a change stands, how
//! far the plan has come, and how it all ended.

use bamboozle_run::{Glyphs, Mark, State};
use bamboozle_tui::{Manner, Stands, View, Work};

use crate::sentences::UNTOUCHED;

/// The word and the mark of each way a change stands, in that order, and
/// last the word of a change made by removing.
const WORDS: &str = "waiting|getting its file|writing|added|failed|not tried|removed";
const MARKS: [Mark; 6] = [
    Mark::Open,
    Mark::Working,
    Mark::Working,
    Mark::Chosen,
    Mark::Failed,
    Mark::Open,
];
/// What stands before what a dry run did not do.
const WOULD: &str = "would have been ";
/// How each run ended, in a sentence.
const ENDED: &[(State, &str)] = &[
    (State::Done, "All done."),
    (State::PartlyDone, "Some of it was not done."),
    (State::Failed, "This did not work."),
];
const DRY: &str = "This was a dry run, so nothing was written.";
const ELSEWHERE: &str =
    "bamboozle was given another Studio folder: your own Bambu Studio was not changed.";
const BAR: usize = 20;
const KILO: u64 = 1024;

/// How a change stands: its word and its mark.
pub(crate) fn word(work: &Work, manner: Manner) -> (String, Mark) {
    let mut words = WORDS.split('|');
    let removed = words.clone().next_back().filter(|_| work.removes);
    let word = words.nth(work.stands as usize).unwrap_or_default();
    let done = work.stands == Stands::Done;
    let word = removed.filter(|_| done).unwrap_or(word);
    let would = (done && manner.dry_run).then_some(WOULD);
    let word = [would.unwrap_or_default(), word].concat();
    (word, MARKS[work.stands as usize])
}

/// How many changes stand so.
fn many(view: &View, stands: Stands) -> usize {
    let so = view.work.iter().filter(|work| work.stands == stands);
    so.count()
}

/// The share of the planned changes that were tried, as a bar and a count.
pub(crate) fn bar(view: &View) -> String {
    let (planned, marks) = (view.work.len(), view.manner.marks);
    let tried = many(view, Stands::Done) + many(view, Stands::Failed);
    let filled = (tried * BAR).checked_div(planned).unwrap_or_default();
    let full = marks.mark(Mark::Filled).repeat(filled);
    let rest = marks.mark(Mark::Empty).repeat(BAR - filled);
    format!("{full}{rest} {tried} of {planned}")
}

/// How many changes were done, failed and, when any, not tried.
pub(crate) fn counts(view: &View) -> String {
    let failed = many(view, Stands::Failed) + view.failed.len();
    let all = [
        (many(view, Stands::Done), "done"),
        (failed, "failed"),
        (many(view, Stands::NotTried), "left"),
    ];
    let told = all.iter().filter(|(count, _)| *count > usize::MIN);
    let told = told.map(|(count, word)| format!("{count} {word}"));
    let dot = view.manner.marks.mark(Mark::Dot);
    told.collect::<Vec<String>>().join(&format!(" {dot} "))
}

/// A count of bytes as a person reads it.
pub(crate) fn sized(bytes: u64) -> String {
    let units = [(bytes, "B"), (bytes / KILO, "kB")];
    let (count, unit) = units[usize::from(bytes >= KILO)];
    format!("{count} {unit}")
}

/// What a run left alone by the manner of it: everything, or the person's own
/// Studio.
fn spared(manner: Manner) -> Option<&'static str> {
    let said = [(manner.dry_run, DRY), (manner.elsewhere, ELSEWHERE)];
    let said = said.into_iter().find(|(so, _)| *so);
    said.map(|(_, what)| what)
}

/// What the details say: the change in this row, then how the run ended and
/// where its audit is, once it has; and with the records, what it spared.
pub(crate) fn details(view: &View, row: Option<usize>) -> Vec<(String, String)> {
    let work = row.and_then(|row| view.work.get(row));
    let change = work.map(|work| change(work, view.manner));
    let how = ENDED.iter().find(|(state, _)| *state == view.state);
    let dry = how.and_then(|_| spared(view.manner));
    let beside = view.failed.iter().map(|(name, why)| (name.as_str(), why));
    let mut told = change.unwrap_or_default();
    told.extend(how.map(|(_, how)| line(("", how))));
    told.extend(dry.map(|dry| line(("", dry))));
    told.extend(beside.map(|(name, why)| line((name, why))));
    let audit = Some(view.audit.as_str()).filter(|audit| !audit.is_empty());
    told.extend(audit.map(|audit| line(("Kept in", audit))));
    let spared = view.details.then_some(UNTOUCHED);
    told.extend(spared.map(|spared| line(("Not touched", spared))));
    told
}

fn change(work: &Work, manner: Manner) -> Vec<(String, String)> {
    let (word, _) = word(work, manner);
    let millis = work.millis;
    let (size, time) = (sized(work.bytes), format!("{millis} ms"));
    let all = [
        ("", work.name.as_str()),
        ("Change", &word),
        ("Size", &size),
        ("Time", &time),
        ("Why", &work.reason),
    ];
    let all = all.into_iter().filter(|(_, what)| !what.is_empty());
    all.map(line).collect()
}

fn line((name, what): (&str, &str)) -> (String, String) {
    (name.to_string(), what.to_string())
}
