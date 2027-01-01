//! Any vendor's catalogue, offered at every nozzle size a person's printers
//! have. A vendor publishes a filament for some sizes, often one; for the
//! others its nearest preset is fitted to the generic one Studio ships for
//! the size. For each offer, one pass over the printer's sizes.

use bamboozle_preset::{preset_from_json, preset_to_json, Preset as Stored};
use bamboozle_preset::{INHERITS_KEY, PRINTERS_KEY};
use bamboozle_run::{Answer, Catalogue};
use bamboozle_run::{Generics, Licence, Offer, Package, Preset, Printer, Refusal};

use crate::preset_form::{made, refusal, sized};

/// Two words: what a generic preset's name begins with, before the family,
/// and how fast plastic may flow, what a fine nozzle allows far less of.
const WORDS: &str = "Generic filament_max_volumetric_speed";
/// How a word of a filament's name ends that says it carries fibres or
/// particles, in small letters.
const FILLED: &str =
    "cf gf esd silk marble glow galaxy celestial metallic metal luminous starlight sparkle wood";
const NOT_FITTED: &str = "has no generic preset in Bambu Studio to be adapted to";

/// A vendor's catalogue with the nozzle sizes it did not publish.
/// Contract: docs/contracts/catalogue.md
pub struct EverySize {
    vendor: Box<dyn Catalogue>,
    generics: Box<dyn Generics>,
}

/// Whether a filament's name says it carries fibres or particles.
fn filled(material: &str) -> bool {
    let small = material.to_lowercase();
    let mut words = small.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| {
        let word = word.trim_end_matches(|letter: char| letter.is_numeric());
        FILLED.split(' ').any(|filler| word.ends_with(filler))
    })
}

/// Whether a size is below every one published. Sizes are written alike, a
/// digit before the point, so that they stand in the order of their text.
fn finer(offer: &Offer, size: &str) -> bool {
    offer.published().all(|published| size < published)
}

/// The published size nearest to this one from below, else the first.
fn nearest(offer: &Offer, size: &str) -> String {
    let below = offer.published().filter(|published| *published < size);
    let found = below.last().or_else(|| offer.published().next());
    found.unwrap_or_default().to_string()
}

/// What a generic preset's name begins with.
fn generic() -> &'static str {
    WORDS.split(' ').next().unwrap_or_default()
}

/// A preset without one of its settings.
fn without(stored: &Stored, left: &str) -> Stored {
    let keys = stored.keys().filter(|key| *key != left);
    keys.fold(Stored::named(stored.name()), |kept, key| {
        let list = stored.value(key).unwrap_or_default().to_vec();
        match stored.text(key) {
            Some(text) => kept.with_text(key, text),
            None => kept.with(key, list),
        }
    })
}

/// The file of a preset without one setting, standing on this parent and for
/// this printer alone.
fn refitted(near: &Preset, left: &str, (parent, at): (&str, &str)) -> Result<String, Refusal> {
    let stored = preset_from_json(near.body.as_bytes());
    let stored = stored.map_err(|cause| refusal(cause.to_string()))?;
    let fitted = without(&stored, left).with(PRINTERS_KEY, vec![at.to_string()]);
    Ok(preset_to_json(&fitted.with_text(INHERITS_KEY, parent)))
}

impl EverySize {
    /// This vendor's catalogue, fitted to these generic presets.
    pub fn of(vendor: Box<dyn Catalogue>, generics: Box<dyn Generics>) -> Self {
        Self { vendor, generics }
    }

    /// The generic preset a filament stands on for a printer at one size:
    /// the one named, else that of the filament's family.
    fn parent(&self, (offer, named): (&Offer, &str), at: &str) -> Option<String> {
        let family = [generic(), offer.family.as_str()].join(" ");
        let mut wanted = [named, family.as_str()].into_iter();
        wanted.find_map(|wanted| self.generics.parent(wanted, at))
    }

    /// Whether an offer can be adapted to a size it is not published for.
    fn adapts(&self, offer: &Offer, size: &str) -> bool {
        let at = sized(&(offer.printer.clone(), size.to_string()));
        let published = offer.published().any(|published| published == size);
        let clogs = finer(offer, size) && filled(&offer.material);
        let barred = [published, clogs].contains(&true);
        !barred && self.parent((offer, generic()), &at).is_some()
    }

    /// An offer with every size of its printer it can be adapted to.
    fn widened(&self, offer: Offer, printers: &[Printer]) -> Offer {
        let own = printers
            .iter()
            .filter(|printer| printer.name == offer.printer);
        let sizes: Vec<String> = own.flat_map(|printer| printer.nozzles.clone()).collect();
        let adapted = sizes.iter().filter(|size| self.adapts(&offer, size));
        let adapted: Vec<String> = adapted.cloned().collect();
        let offered = |size: &String| offer.nozzles.contains(size) || adapted.contains(size);
        let nozzles = sizes.into_iter().filter(offered).collect();
        Offer {
            nozzles,
            adapted,
            ..offer
        }
    }

    /// The generic preset a filament stands on, or the refusal naming it.
    fn standing(&self, wanted: (&Offer, &str), at: &str) -> Result<String, Refusal> {
        let (offer, _) = wanted;
        let missing = || refusal(format!("{} @{at} {NOT_FITTED}", offer.material));
        self.parent(wanted, at).ok_or_else(missing)
    }

    /// The vendor's nearest preset, fitted to another size.
    fn fitted(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, size) = wanted;
        let at = sized(&(offer.printer.clone(), size.to_string()));
        let (near, read) = self
            .vendor
            .preset(package, (offer, &nearest(offer, size)))?;
        let parent = self.standing((offer, &near.inherits), &at)?;
        let left = WORDS.split(' ').next_back().filter(|_| finer(offer, size));
        let fitted = refitted(&near, left.unwrap_or_default(), (&parent, &at))?;
        let made = made((&self.named(wanted), &at), fitted.as_bytes());
        made.map(|made| (made, read))
    }
}

impl Catalogue for EverySize {
    fn vendor(&self) -> &str {
        self.vendor.vendor()
    }
    fn publisher(&self) -> &str {
        self.vendor.publisher()
    }
    fn hosts(&self) -> Vec<String> {
        self.vendor.hosts()
    }
    fn licence(&self) -> Licence {
        self.vendor.licence()
    }
    fn package_name(&self) -> &str {
        self.vendor.package_name()
    }
    fn page(&self) -> &str {
        self.vendor.page()
    }
    fn offers(&self, package: &Package, printers: &[Printer]) -> Answer<Vec<Offer>> {
        let (offers, read) = self.vendor.offers(package, printers)?;
        let widened = offers
            .into_iter()
            .map(|offer| self.widened(offer, printers));
        Ok((widened.collect(), read))
    }
    fn named(&self, wanted: (&Offer, &str)) -> String {
        self.vendor.named(wanted)
    }
    fn preset(&self, package: &Package, wanted: (&Offer, &str)) -> Answer<Preset> {
        let (offer, size) = wanted;
        match offer.adapted.iter().any(|adapted| adapted == size) {
            true => self.fitted(package, wanted),
            false => self.vendor.preset(package, wanted),
        }
    }
}
