//! How each vendor's package arrives: brought by the person for the vendors
//! named so, fetched from the vendor's own site for every other.

use std::path::PathBuf;
use std::time::SystemTime;

use bamboozle_catalogue::{Bring, Carry, Keep};
use bamboozle_run::{Acquisition, Answer, Catalogue, Package};

/// The acquisition the command is composed with.
pub struct Arrivals {
    /// Each vendor whose package the person brings, with where it is looked
    /// for; once found it is kept.
    pub brought: Vec<(String, Keep)>,
    /// A vendor whose files stand in a folder the command was given: there is
    /// nothing for the person to bring.
    pub given: Option<(String, Bring)>,
    /// What every other vendor's package arrives by: fetched, else the one
    /// kept, else the one the program carries.
    pub fetch: Carry,
}

impl Arrivals {
    /// The way this vendor's package arrives.
    fn way(&self, vendor: &dyn Catalogue) -> &dyn Acquisition {
        let maker = vendor.vendor();
        let mut brought = self.brought.iter().filter(|(named, _)| named == maker);
        let mut given = self.given.iter().filter(|(named, _)| named == maker);
        let brought = brought.next().map(|(_, keep)| keep as &dyn Acquisition);
        let given = given.next().map(|(_, bring)| bring as &dyn Acquisition);
        brought.or(given).unwrap_or(&self.fetch)
    }
}

impl Acquisition for Arrivals {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        self.way(vendor).package(vendor)
    }
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        self.way(vendor).contacts(vendor)
    }
    fn folder(&self, vendor: &dyn Catalogue) -> Option<PathBuf> {
        let given = self.given.iter().any(|(maker, _)| maker == vendor.vendor());
        self.way(vendor).folder(vendor).filter(|_| !given)
    }
    fn retrieved(&self, vendor: &dyn Catalogue) -> Option<SystemTime> {
        self.way(vendor).retrieved(vendor)
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        self.way(vendor).whose(vendor)
    }
}
