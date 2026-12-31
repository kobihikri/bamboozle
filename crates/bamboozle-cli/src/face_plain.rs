use std::path::Path;

use bamboozle_run::{Chosen, Face, Maker, Offer, Outcome, Plan, Record, Tick, Verdict};

use crate::choosing::{held, tick};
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

    /// The tick the flags leave an offer: at the size they name when they
    /// ask for it, at the size it is installed in when they do not ask it
    /// away, and none otherwise. They ask only on the printer they name.
    fn tick(&self, place: usize, offer: &Offer, installed: &[String]) -> Option<Tick> {
        let flags = &self.flags;
        let named = flags.printer.as_ref();
        let here = named.is_none_or(|printer| *printer == offer.printer);
        let kept = held(offer, installed);
        if here && flags.add.contains(&offer.material) {
            return Some(tick(place, offer, flags.nozzle.clone().or(kept)));
        }
        let away = here && flags.remove.contains(&offer.material);
        let kept = kept.filter(|_| !away);
        kept.map(|size| tick(place, offer, Some(size)))
    }
}

impl Face for Plain<'_> {
    fn ask(&self, makers: &[Maker]) -> Option<Vec<usize>> {
        Some((usize::MIN..makers.len()).collect())
    }
    fn announce(&self, hosts: &[String], whose: &str) {
        if !hosts.is_empty() {
            (self.say)(&sentences::contacting(hosts));
        }
        (self.say)(whose);
    }
    fn choose(&self, offers: &[Offer], installed: &[String]) -> Chosen {
        let shown = offers.iter().enumerate();
        let ticks = shown.filter_map(|(place, offer)| self.tick(place, offer, installed));
        Chosen::Ticks(ticks.collect())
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
