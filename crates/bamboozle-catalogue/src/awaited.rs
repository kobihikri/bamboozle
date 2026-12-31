//! A package only the person can download, waited for: the vendor's page is
//! opened, and the file is taken as soon as it lands. The wait has no limit of
//! its own; it goes on for as long as the person does.

use std::iter;
use std::path::PathBuf;
use std::time::SystemTime;

use bamboozle_run::{Acquisition, Answer, Catalogue, Package};

/// The awaiting of what another strategy finds once the person brought it.
/// Contract: docs/contracts/acquisition.md
pub struct Awaited<'a> {
    had: &'a dyn Acquisition,
    /// Opens a page for the person.
    open: &'a dyn Fn(&str),
    /// Lets a moment pass and answers whether the person still waits.
    go_on: &'a dyn Fn() -> bool,
}

impl<'a> Awaited<'a> {
    /// The awaiting of what this strategy finds.
    pub fn over(
        had: &'a dyn Acquisition,
        open: &'a dyn Fn(&str),
        go_on: &'a dyn Fn() -> bool,
    ) -> Self {
        Self { had, open, go_on }
    }

    /// Opens the vendor's page and looks until the file is there and no
    /// longer changes, or the person stops.
    fn waited(&self, vendor: &dyn Catalogue) -> Option<(Package, u64)> {
        (self.open)(vendor.page());
        let mut looks = iter::from_fn(|| (self.go_on)().then(|| self.had.package(vendor).ok()));
        let mut before = None;
        looks.find_map(|found| {
            let settled = found.is_some() && found == before;
            before = found;
            before.clone().filter(|_| settled)
        })
    }
}

impl Acquisition for Awaited<'_> {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        let brought = self.had.folder(vendor).is_some();
        self.had.package(vendor).or_else(|refused| {
            let landed = brought.then(|| self.waited(vendor)).flatten();
            landed.ok_or(refused)
        })
    }
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        self.had.contacts(vendor)
    }
    fn folder(&self, vendor: &dyn Catalogue) -> Option<PathBuf> {
        self.had.folder(vendor)
    }
    fn retrieved(&self, vendor: &dyn Catalogue) -> Option<SystemTime> {
        self.had.retrieved(vendor)
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        self.had.whose(vendor)
    }
}
