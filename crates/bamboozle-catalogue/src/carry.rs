//! A vendor's list as the program carries it, answered when another strategy
//! could not have it. The list is dated when the copy was made.

use std::path::PathBuf;
use std::time::SystemTime;

use bamboozle_preset::CatalogueSource;
use bamboozle_run::{Acquisition, Answer, Catalogue, Package};

use crate::carried::CarriedCatalogue;
use crate::keep::answered;

/// The list the program carries, behind another strategy.
/// Contract: docs/contracts/acquisition.md
pub struct Carry {
    had: Box<dyn Acquisition>,
    copy: CarriedCatalogue,
    when: SystemTime,
}

impl Carry {
    /// This copy, made at this moment, behind what this strategy has.
    pub fn behind(had: Box<dyn Acquisition>, (copy, when): (CarriedCatalogue, SystemTime)) -> Self {
        Self { had, copy, when }
    }
}

impl Acquisition for Carry {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        self.had.package(vendor).or_else(|refused| {
            let source = format!(
                "the copy of {}'s list that came with the program",
                vendor.vendor()
            );
            let listed = self.copy.index().map_err(|_| refused);
            listed.map(|bytes| answered(bytes, source))
        })
    }
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        self.had.contacts(vendor)
    }
    fn folder(&self, vendor: &dyn Catalogue) -> Option<PathBuf> {
        self.had.folder(vendor)
    }
    fn retrieved(&self, vendor: &dyn Catalogue) -> Option<SystemTime> {
        self.had.retrieved(vendor).or(Some(self.when))
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        self.had.whose(vendor)
    }
}
