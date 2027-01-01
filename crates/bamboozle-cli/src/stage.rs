//! The states of a run that is not asking, each as the page of what the view
//! holds: the look around, the review, the wait for Studio, the work and
//! its result.

use bamboozle_run::{Glyphs, Mark, State};
use bamboozle_tui::{Call, Item, Page, Stands, View, Work};

use crate::keys::named;
use crate::sentences::contacting;
use crate::told::{bar, counts, details, sized, word};

/// What one state shows, but for its frame.
type Stage = fn(&View) -> Page;

/// Which states a page stands for, its name, and what it shows.
const STAGES: &[(&[State], &str, Stage)] = &[
    (&[State::Looking], "Looking", looking),
    (&[State::Reviewing], "Review", reviewing),
    (&[State::WaitingForStudio], "Close Bambu Studio", waiting),
    (&[State::Applying, State::Verifying], "Work", working),
    (
        &[State::Done, State::PartlyDone, State::Failed],
        "How it went",
        ending,
    ),
];
const REVIEW_KEYS: &str = "enter go ahead|arrows move|esc back|q quit";
const WAIT_KEYS: &str = "enter it is closed|q quit";
const WORK_KEYS: &str = "esc stop the work";
const RESULT_KEYS: &str = "enter try again|d records|arrows move|esc back|q quit";
const NOTHING_CHANGES: &str = "There is nothing to change.";
const CHANGES: &str = "What will change";
const STAYS: &str = "Everything else in Bambu Studio stays as it is.";
const CLOSE: &str =
    "Bambu Studio is open. Close it, then press Enter, so that it does not write over the change.";
/// What a row of the review does, by whether it removes, and its mark.
const DOES: [(&str, Mark); 2] = [("add", Mark::Added), ("remove", Mark::Removed)];

/// The page of the state the view is in, below the places on the way to it;
/// none for a state in which the person is asked.
pub(crate) fn page(view: &View, (trail, context): (&[String], &str)) -> Option<Page> {
    let (_, name, stage) = STAGES
        .iter()
        .find(|(states, ..)| states.contains(&view.state))?;
    let shown = stage(view);
    let row = view.cursor;
    let last = shown.items.len().saturating_sub(usize::from(true));
    let here = [name.to_string()];
    Some(Page {
        context: context.to_string(),
        path: trail.iter().chain(&here).cloned().collect(),
        cursor: busy(view).unwrap_or(row).min(last),
        manner: view.manner,
        ..shown
    })
}

/// The row of the change in hand, while there is one.
fn busy(view: &View) -> Option<usize> {
    let works = [State::Applying, State::Verifying].contains(&view.state);
    let ends = |work: &Work| work.stands == Stands::Waiting;
    let next = view.work.iter().position(ends).unwrap_or(view.work.len());
    works.then(|| next.saturating_sub(usize::from(true)))
}

/// Whose files are being had, and from where.
fn looking(view: &View) -> Page {
    let calls = view.calls.last().map(|call| call.says.clone());
    let hosts = (!view.hosts.is_empty()).then(|| contacting(&view.hosts));
    let said = [hosts, Some(view.whose.clone()), calls];
    let said: Vec<String> = said.into_iter().flatten().collect();
    Page {
        empty: said.join(" "),
        ..Page::default()
    }
}

/// One change of the plan, by what it does.
fn planned(work: &Work) -> Item {
    let (does, mark) = DOES[usize::from(work.removes)];
    item(&work.name, (does.to_string(), Some(mark)))
}

fn reviewing(view: &View) -> Page {
    let items: Vec<Item> = view.work.iter().map(planned).collect();
    let (adds, removes) = (view.adds.len(), view.removes.len());
    let dot = view.manner.marks.mark(Mark::Dot);
    let does = [
        !items.is_empty(),
        items.len() > usize::from(true),
        true,
        true,
    ];
    Page {
        items,
        empty: NOTHING_CHANGES.to_string(),
        details: promised(view),
        status: format!("add {adds} {dot} remove {removes}"),
        keys: named(REVIEW_KEYS, &does),
        ..Page::default()
    }
}

/// Where the changes are made, and that nothing else is touched.
fn promised(view: &View) -> Vec<(String, String)> {
    let all = [("", CHANGES), ("In", view.folder.as_str()), ("", STAYS)];
    all.map(|(name, what)| (name.to_string(), what.to_string()))
        .to_vec()
}

fn waiting(view: &View) -> Page {
    Page {
        details: vec![(String::new(), CLOSE.to_string())],
        status: String::new(),
        keys: named(WAIT_KEYS, &[true, true]),
        ..reviewing(view)
    }
}

fn working(view: &View) -> Page {
    Page {
        items: view.work.iter().map(|work| changed(work, view)).collect(),
        details: details(view, busy(view)),
        status: bar(view),
        keys: vec![WORK_KEYS.to_string()],
        ..Page::default()
    }
}

/// The changes as they ended, or the records behind them when asked for.
fn ending(view: &View) -> Page {
    let items = rows(view);
    let over = !view.audit.is_empty();
    let does = [!over, true, items.len() > usize::from(true), true, true];
    let why = view.failed.iter().map(|(_, why)| why.clone());
    Page {
        items,
        empty: why.collect::<Vec<String>>().join(" "),
        details: details(view, (!view.details).then_some(view.cursor)),
        status: counts(view),
        keys: named(RESULT_KEYS, &does),
        ..Page::default()
    }
}

/// The rows of a result: its changes, or its records.
fn rows(view: &View) -> Vec<Item> {
    if view.details {
        return view.calls.iter().map(record).collect();
    }
    view.work.iter().map(|work| changed(work, view)).collect()
}

/// One call the run made, with what it moved and how long it took.
fn record(call: &Call) -> Item {
    let figures = format!("{}  {} ms", sized(call.bytes), call.millis);
    item(&call.says, (figures, None))
}

/// One change with how it stands.
fn changed(work: &Work, view: &View) -> Item {
    let (word, mark) = word(work, view.manner);
    item(&work.name, (word, Some(mark)))
}

fn item(name: &str, (note, mark): (String, Option<Mark>)) -> Item {
    Item {
        name: name.to_string(),
        note,
        mark,
        ..Item::default()
    }
}
