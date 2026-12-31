//! How each vendor's package arrives: brought by the person for the vendors
//! named so, fetched from the vendor's own site for every other.

use bamboozle_catalogue::{Bring, Fetch};
use bamboozle_run::{Acquisition, Answer, Catalogue, Package};

/// The acquisition the command is composed with.
pub struct Arrivals {
    /// Each vendor whose package the person brings, with where it is looked
    /// for.
    pub brought: Vec<(String, Bring)>,
    /// The fetch every other vendor's package arrives by.
    pub fetch: Fetch,
}

impl Arrivals {
    /// The way this vendor's package arrives.
    fn way(&self, vendor: &dyn Catalogue) -> &dyn Acquisition {
        let named = |(maker, _): &&(String, Bring)| maker == vendor.vendor();
        let brought = self.brought.iter().find(named);
        brought.map_or(&self.fetch, |(_, bring)| bring)
    }
}

impl Acquisition for Arrivals {
    fn package(&self, vendor: &dyn Catalogue) -> Answer<Package> {
        self.way(vendor).package(vendor)
    }
    fn contacts(&self, vendor: &dyn Catalogue) -> Vec<String> {
        self.way(vendor).contacts(vendor)
    }
    fn whose(&self, vendor: &dyn Catalogue) -> String {
        self.way(vendor).whose(vendor)
    }
}
