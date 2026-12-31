//! The acquisition contract suite: `docs/contracts/acquisition.md`, the
//! fetch strategy held against a server on this machine.

use bamboozle_catalogue::Fetch;
use bamboozle_run::{Acquisition, Answer, Catalogue, Licence, Offer, Package, Preset, Printer};
use std::time::{Duration, Instant};

mod awaited;
mod brought;
mod carried;
mod kept;
mod opened;
mod owned;
mod served;
use served::{listening, reply, seen, serving, untouched};

const PACKAGE_NAME: &str = "stand-in-presets.zip";
const PACKAGE: &str = "the stand-in vendor's package, twenty bytes and more";
const ASKED: &str = "GET /stand-in-presets.zip HTTP/1.1";
/// How the stand-in site answers: with the file, with a refusal, and by
/// pointing somewhere else.
const FOUND: &str = "200 Here It Is";
const FORBIDDEN: &str = "403 Not For You";
const MOVED: &str = "302 Over There";
const ELSEWHERE: &str = "files.elsewhere.example";
/// A size limit the package is longer than, and one it fits.
const SMALL: u64 = 8;
const ROOMY: u64 = 4096;
const SHORT_WAIT: Duration = Duration::from_millis(300);
const PATIENT: Duration = Duration::from_secs(5);
/// What each refusal is told by.
const WHY: [&str; 4] = [
    "refused by the site",
    "unreachable",
    "time limit",
    "size limit",
];

/// A vendor that publishes one package on a page, naming its hosts.
struct Vendor {
    page: String,
    hosts: Vec<String>,
}

impl Catalogue for Vendor {
    fn vendor(&self) -> &str {
        ELSEWHERE
    }
    fn hosts(&self) -> Vec<String> {
        self.hosts.clone()
    }
    fn licence(&self) -> Licence {
        let (name, stated_at) = (self.page.clone(), self.page.clone());
        Licence { name, stated_at }
    }
    fn package_name(&self) -> &str {
        PACKAGE_NAME
    }
    fn page(&self) -> &str {
        &self.page
    }
    fn offers(&self, _package: &Package, _printers: &[Printer]) -> Answer<Vec<Offer>> {
        Ok((Vec::new(), u64::MIN))
    }
    fn named(&self, (_, nozzle): (&Offer, &str)) -> String {
        nozzle.to_string()
    }
    fn preset(&self, _package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, nozzle) = wanted;
        let (name, inherits) = (nozzle.to_string(), String::new());
        let body = offer.material.clone();
        let preset = Preset {
            name,
            inherits,
            body,
        };
        Ok((preset, u64::MIN))
    }
}

/// What a fetch answers a vendor whose site replies once with this, and
/// the request the site saw.
fn fetched(limits: (Duration, u64), answer: (&str, &[String], &str)) -> (Answer<Package>, String) {
    let (listener, host, page) = listening();
    let (status, headers, body) = answer;
    let (patience, limit) = limits;
    let site = serving(listener, reply(status, headers, body));
    let (hosts, at) = (vec![host], page.clone());
    let made = Fetch::within(patience, limit).package(&Vendor { page, hosts });
    (made, seen(&at, site))
}

/// Why a fetch was refused; nothing when it was not.
fn why(made: Answer<Package>) -> String {
    made.err().map(|refused| refused.reason).unwrap_or_default()
}

// contract: ACQ-1, ACQ-9
#[test]
fn fetch_answers_the_package_and_where_it_came_from() {
    let (made, seen) = fetched((PATIENT, ROOMY), (FOUND, &[], PACKAGE));

    let (package, moved) = made.unwrap_or_else(|refused| panic!("no package: {refused:?}"));
    assert_eq!(package.bytes, PACKAGE.as_bytes());
    assert!(package.source.ends_with(PACKAGE_NAME), "{package:?}");
    assert_eq!(usize::try_from(moved).ok(), Some(PACKAGE.len()));
    assert_eq!(seen, ASKED);
}

// contract: ACQ-2
#[test]
fn fetch_contacts_only_the_named_hosts() {
    let (unnamed, _, page) = listening();
    let (other, _, away) = listening();
    let hosts = vec![ELSEWHERE.to_string()];
    let stranger = Fetch::within(PATIENT, ROOMY).package(&Vendor { page, hosts });
    let location = vec![format!("Location: {away}{PACKAGE_NAME}")];

    let (sent_away, _) = fetched((PATIENT, ROOMY), (MOVED, &location, PACKAGE));

    assert!(stranger.is_err(), "a host nobody named: {stranger:?}");
    assert!(untouched(&unnamed), "and nothing was sent to it");
    assert!(sent_away.is_err(), "a site pointing away: {sent_away:?}");
    assert!(untouched(&other), "and nobody followed it there");
}

// contract: ACQ-3
#[test]
fn fetch_gives_up_at_its_limits_naming_them() {
    let (silent, host, page) = listening();
    let hosts = vec![host];
    let began = Instant::now();
    let [_, _, slow, large] = WHY;

    let waited = Fetch::within(SHORT_WAIT, ROOMY).package(&Vendor { page, hosts });
    let (crowded, _) = fetched((PATIENT, SMALL), (FOUND, &[], PACKAGE));

    let (waited, crowded) = (why(waited), why(crowded));
    assert!(began.elapsed() < PATIENT, "it gave up in time");
    assert!(waited.contains(slow), "the time limit is named: {waited:?}");
    assert!(crowded.contains(large), "the size limit: {crowded:?}");
    drop(silent);
}

// contract: ACQ-4
#[test]
fn a_sites_refusal_is_told_apart_from_unreachable() {
    let (closed, host, page) = listening();
    let hosts = vec![host];
    drop(closed);
    let [refused, unreachable, _, _] = WHY;

    let (forbidden, _) = fetched((PATIENT, ROOMY), (FORBIDDEN, &[], FORBIDDEN));
    let gone = Fetch::within(PATIENT, ROOMY).package(&Vendor { page, hosts });

    let (forbidden, gone) = (why(forbidden), why(gone));
    assert!(
        forbidden.contains(refused),
        "a site saying no: {forbidden:?}"
    );
    assert!(gone.contains(unreachable), "a site not there: {gone:?}");
    assert!(!forbidden.contains(unreachable) && !gone.contains(refused));
}
