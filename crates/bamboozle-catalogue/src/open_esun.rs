//! eSUN's filaments as the Open Filament Database publishes them, under the
//! MIT licence: eSUN's own files may neither be fetched by a program nor
//! passed on. A preset there sets the temperatures, the density and, where
//! known, the fan of a filament, and leaves the rest to a generic preset it
//! names for no printer; here it stands on the one Studio ships for the
//! printer asked. One pass over the package for the offers, one for a preset.

use bamboozle_preset::{preset_to_json, Preset as Stored, INHERITS_KEY};
use bamboozle_run::{Answer, Catalogue, Generics, Licence};
use bamboozle_run::{Offer, Package, Preset, Printer, Refusal};

use crate::open_package::{filaments, OpenFilament};
use crate::preset_form::{family, made, named, refusal, size, sized};

/// Two words: the vendor's name, and the licence of the files.
const WORDS: &str = "eSUN MIT";
const PUBLISHER: &str = "the Open Filament Database";
/// The package, and where its licence is stated.
const PUBLISHED: &str = "https://api.openfilamentdatabase.org/orcaslicer/bundles/esun_3d.zip";
const LICENSED_AT: &str =
    "https://github.com/OpenFilamentCollective/open-filament-database/blob/main/LICENSE";
const BETWEEN: char = '/';
const NOT_MADE: &str =
    "has no generic preset in Bambu Studio to stand on, or is not in eSUN's list";

/// eSUN's catalogue, read from open data.
/// Contract: docs/contracts/catalogue.md
pub struct OpenEsun {
    generics: Box<dyn Generics>,
}

impl OpenEsun {
    /// The catalogue whose presets stand on these generic ones.
    pub fn over(generics: Box<dyn Generics>) -> Self {
        Self { generics }
    }

    /// A filament's offer for a printer, at the nozzle sizes there is a
    /// generic preset for.
    fn offer(&self, filament: &OpenFilament, printer: &Printer) -> Offer {
        let stands = |nozzle: &&String| {
            let at = sized(&(printer.name.clone(), nozzle.to_string()));
            self.generics.parent(&filament.parent, &at).is_some()
        };
        Offer {
            printer: printer.name.clone(),
            material: filament.material.clone(),
            family: family(&filament.parent),
            adapted: Vec::new(),
            nozzles: printer.nozzles.iter().filter(stands).cloned().collect(),
        }
    }

    /// The preset of an offer as the package holds it, standing on the
    /// generic one for the printer asked, with the vendor as its maker.
    fn standing(
        &self,
        package: &Package,
        (offer, printer): (&Offer, &str),
    ) -> Result<Stored, Refusal> {
        let mut held = filaments(package)?.into_iter();
        let wanted = held.find(|one| one.material == offer.material);
        let standing = wanted.and_then(|one| {
            let parent = self.generics.parent(&one.parent, printer)?;
            let stored = one.stored.with_text(INHERITS_KEY, &parent);
            Some(stored.with("filament_vendor", vec![vendor().to_string()]))
        });
        standing.ok_or_else(|| refusal(format!("{} @{printer} {NOT_MADE}", offer.material)))
    }
}

/// The vendor's name.
fn vendor() -> &'static str {
    WORDS.split_whitespace().next().unwrap_or_default()
}

impl Catalogue for OpenEsun {
    fn vendor(&self) -> &str {
        vendor()
    }
    fn publisher(&self) -> &str {
        PUBLISHER
    }
    fn hosts(&self) -> Vec<String> {
        let host = PUBLISHED.split(BETWEEN).find(|part| part.contains('.'));
        host.map(str::to_string).into_iter().collect()
    }
    fn licence(&self) -> Licence {
        let name = WORDS.split_whitespace().last();
        let name = name.unwrap_or_default().to_string();
        let stated_at = LICENSED_AT.to_string();
        Licence { name, stated_at }
    }
    fn package_name(&self) -> &str {
        PUBLISHED.rsplit(BETWEEN).next().unwrap_or_default()
    }
    fn page(&self) -> &str {
        PUBLISHED.trim_end_matches(self.package_name())
    }
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>> {
        let held = filaments(package)?;
        let of = |printer| held.iter().map(move |one| self.offer(one, printer));
        let offers = printers.iter().flat_map(of);
        let offers = offers.filter(|offer| !offer.nozzles.is_empty());
        Ok((offers.collect(), size(&package.bytes)))
    }
    fn named(&self, wanted: (&Offer, &str)) -> String {
        let (name, _) = named(self.vendor(), wanted);
        name
    }
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let ((offer, _), (name, printer)) = (wanted, named(vendor(), wanted));
        let stored = preset_to_json(&self.standing(package, (offer, &printer))?);
        let made = made((&name, &printer), stored.as_bytes())?;
        Ok((made, size(&package.bytes)))
    }
}
