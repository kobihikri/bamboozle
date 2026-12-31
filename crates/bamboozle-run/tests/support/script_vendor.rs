use std::path::PathBuf;

use bamboozle_run::{Acquisition, Answer, Catalogue, Licence, Offer, Package, Preset, Printer};

use super::script::{refusal, Script, FOLDER, NO_BYTES};

pub const VENDOR: &str = "Stand-in Filaments";
pub const HOST: &str = "files.stand-in.example";
pub const WHOSE: &str = "the stand-in manufacturer's own files";
pub const PACKAGE: &str = "acquisition.package";
pub const OFFERS: &str = "catalogue.offers";
pub const NO_PACKAGE: &str = "the stand-in package was not brought";
pub const NO_PRESET: &str = "the stand-in vendor has no such preset";
pub const PRESET: &str = "catalogue.preset";
/// The bytes the stand-in says its package moved.
pub const PACKAGE_BYTES: u64 = 4096;
pub const PACKAGE_NAME: &str = "stand-in.zip";
pub const BODY: &str = "the stand-in preset's settings";
const INHERITED: &str = "Generic stand-in";

/// The name the stand-in vendor gives a preset, in the form the tool promises.
pub fn preset_name(offer: &Offer, nozzle: &str) -> String {
    let (material, printer) = (&offer.material, &offer.printer);
    format!("{VENDOR} {material} @{printer} {nozzle} nozzle")
}

impl Catalogue for Script {
    fn vendor(&self) -> &str {
        VENDOR
    }
    fn hosts(&self) -> Vec<String> {
        vec![HOST.to_string()]
    }
    fn licence(&self) -> Licence {
        Licence {
            name: VENDOR.to_string(),
            stated_at: HOST.to_string(),
        }
    }
    fn package_name(&self) -> &str {
        PACKAGE_NAME
    }
    fn page(&self) -> &str {
        HOST
    }
    fn offers(&self, _package: &Package, _printers: &[Printer]) -> Answer<Vec<Offer>> {
        self.note(OFFERS);
        Ok((self.offers.clone(), NO_BYTES))
    }
    fn named(&self, (offer, nozzle): (&Offer, &str)) -> String {
        preset_name(offer, nozzle)
    }
    fn preset(&self, _package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        self.note(PRESET);
        let (offer, nozzle) = wanted;
        if self.no_presets.contains(&preset_name(offer, nozzle)) {
            return Err(refusal(NO_PRESET));
        }
        let preset = Preset {
            name: preset_name(offer, nozzle),
            inherits: INHERITED.to_string(),
            body: BODY.to_string(),
        };
        Ok((preset, NO_BYTES))
    }
}

impl Acquisition for Script {
    fn package(&self, _vendor: &dyn Catalogue) -> Answer<Package> {
        self.note(PACKAGE);
        if self.missing.borrow_mut().pop_front().unwrap_or(false) {
            return Err(refusal(NO_PACKAGE));
        }
        let package = Package {
            bytes: Vec::new(),
            source: HOST.to_string(),
        };
        Ok((package, PACKAGE_BYTES))
    }
    fn folder(&self, _vendor: &dyn Catalogue) -> Option<PathBuf> {
        Some(PathBuf::from(FOLDER))
    }
    fn whose(&self, _vendor: &dyn Catalogue) -> String {
        WHOSE.to_string()
    }
}
