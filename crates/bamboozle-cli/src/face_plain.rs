use std::path::Path;

use bamboozle_run::{Face, Offer, Outcome, Plan, Record, Tick, Verdict};

use crate::choosing::holds;
use crate::flags::Flags;
use crate::sentences;

/// The face that speaks in plain lines and never waits for a key: what it
/// answers was decided by the flags it is built with.
/// Contract: docs/contracts/face.md
pub struct Plain<'a> {
    flags: Flags,
    say: &'a dyn Fn(&str),
}

impl<'a> Plain<'a> {
    /// A face answering from `flags` and handing each line it says to `say`.
    pub fn new(flags: Flags, say: &'a dyn Fn(&str)) -> Plain<'a> {
        Plain { flags, say }
    }

    /// Whether the flags leave this offer ticked: asked for, or installed
    /// and not asked away, on the printer the flags name.
    fn wants(&self, offer: &Offer, installed: &[String]) -> bool {
        let flags = &self.flags;
        let named = flags.printer.as_ref();
        let here = named.is_none_or(|printer| *printer == offer.printer);
        let kept = holds(offer, installed) && !flags.remove.contains(&offer.material);
        here && (flags.add.contains(&offer.material) || kept)
    }

    /// The tick of an offer, at the nozzle size the flags name or its first.
    fn tick(&self, offer: usize, shown: &Offer) -> Tick {
        let asked = self.flags.nozzle.clone();
        let nozzle = asked.or(shown.nozzles.first().cloned());
        Tick {
            offer,
            nozzle: nozzle.unwrap_or_default(),
        }
    }
}

impl Face for Plain<'_> {
    fn announce(&self, hosts: &[String], whose: &str) {
        (self.say)(&sentences::contacting(hosts));
        (self.say)(whose);
    }
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Option<Vec<Tick>> {
        let shown = offers.iter().enumerate();
        let wanted = shown.filter(|(_, offer)| self.wants(offer, installed));
        Some(
            wanted
                .map(|(place, offer)| self.tick(place, offer))
                .collect(),
        )
    }
    fn review(&self, plan: &Plan, folder: &Path) -> Verdict {
        for change in &plan.changes {
            (self.say)(&sentences::change(change));
        }
        (self.say)(&sentences::within(folder));
        if self.flags.yes {
            return Verdict::Approved;
        }
        Verdict::Quit
    }
    fn close_studio(&self) -> bool {
        (self.say)(sentences::CLOSE_STUDIO);
        false
    }
    fn stopped(&self) -> bool {
        false
    }
    fn retry(&self, reason: &str) -> bool {
        (self.say)(&sentences::failed(reason));
        false
    }
    fn show(&self, record: &Record) {
        let (said, measured) = (sentences::said(record), sentences::measured(record));
        (self.say)(&format!("{said}  {measured}"));
    }
    fn result(&self, outcome: &Outcome) {
        (self.say)(&sentences::counts(outcome));
        for (name, refusal) in &outcome.failed {
            (self.say)(&format!("{name}: {}", refusal.reason));
        }
        (self.say)(&sentences::audit(outcome));
    }
}
