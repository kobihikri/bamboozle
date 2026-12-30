//! The vendor contract suite: `docs/contracts/catalogue.md`, held against
//! every vendor's strategy, each given a package shaped like its own.

use bamboozle_preset::{json_text, NAME_KEY};
use bamboozle_run::{Offer, Package, Printer};

mod rows;
use rows::{rows, Row};

/// A printer no vendor serves, and packages no vendor publishes.
const STRANGER: &str = "Nobody's Printer";
const FOREIGN: [&str; 3] = ["", "PK\u{3}\u{4} a bundle", r#"{"filaments":[]}"#];

/// The printers of a row: the one set up alone, or a stranger with the
/// same nozzle sizes.
fn set_up(row: &Row, served: bool) -> Vec<Printer> {
    let stranger = Printer {
        name: STRANGER.to_string(),
        nozzles: row.printer.nozzles.clone(),
    };
    vec![[stranger, row.printer.clone()][usize::from(served)].clone()]
}

/// The name the tool promises for an offer at a nozzle size: the vendor's
/// name stands first, once.
fn promised(row: &Row, offer: &Offer, nozzle: &str) -> String {
    let (vendor, _) = row.named;
    let (material, printer) = (&offer.material, &offer.printer);
    let branded = format!("{vendor} {material}");
    let own = usize::from(material.starts_with(vendor));
    let filament = [&branded, material][own];
    format!("{filament} @{printer} {nozzle} nozzle")
}

// contract: CAT-1, CAT-2
#[test]
fn each_vendor_answers_its_name_hosts_and_licence() {
    for row in rows() {
        let (vendor, host) = row.named;
        let licence = row.catalogue.licence();
        assert_eq!(row.catalogue.vendor(), vendor);
        assert!(row.catalogue.hosts().contains(&host.to_string()), "{host}");
        assert!(!licence.name.is_empty(), "the licence of {vendor} is named");
        assert!(!licence.stated_at.is_empty(), "and where: {licence:?}");
    }
}

// contract: CAT-3, CAT-6, CAT-7
#[test]
fn offers_are_one_per_filament_for_the_printers_set_up() {
    for row in rows() {
        let served = row.catalogue.offers(&row.package, &set_up(&row, true));
        let strange = row.catalogue.offers(&row.package, &set_up(&row, false));
        let (read, _) = row.read;
        assert_eq!(served, Ok((row.offers.clone(), read)));
        assert_eq!(strange, Ok((Vec::new(), read)));
    }
}

/// Holds one offer's preset to its promised name, its file's parent and
/// the bytes of its file.
fn holds(row: &Row, offer: &Offer) {
    let nozzle = offer.nozzles.last().cloned().unwrap_or_default();
    let made = row.catalogue.preset(&row.package, (offer, &nozzle));
    let (preset, read) = made.unwrap_or_else(|refused| panic!("no preset: {refused:?}"));
    let written = json_text(preset.body.as_bytes(), NAME_KEY);
    let (_, file) = row.read;
    assert_eq!(preset.name, promised(row, offer, &nozzle));
    assert_eq!(written.as_deref(), Some(preset.name.as_str()));
    assert_eq!((preset.inherits.as_str(), read), (row.inherits, file));
}

// contract: CAT-4, CAT-7
#[test]
fn a_preset_is_named_in_the_promised_form_and_inherits_as_published() {
    for row in rows() {
        row.offers.iter().for_each(|offer| holds(&row, offer));
    }
}

/// Holds that a row refuses a package of another shape, saying whose
/// shape it is not.
fn refuses(row: &Row, foreign: &str) {
    let (bytes, source) = (foreign.as_bytes().to_vec(), STRANGER.to_string());
    let package = Package { bytes, source };
    let (vendor, _) = row.named;
    let offers = row.catalogue.offers(&package, &set_up(row, true));
    let wanted = row.offers.first().map(|offer| (offer, foreign));
    let preset = wanted.map(|wanted| row.catalogue.preset(&package, wanted));
    let why = offers.err().map(|refused| refused.reason);
    let why = why.unwrap_or_default();
    assert!(why.contains(vendor), "whose shape it is not: {why:?}");
    assert!(matches!(preset, Some(Err(_))), "no preset of {foreign:?}");
}

// contract: CAT-5
#[test]
fn a_package_of_another_shape_is_refused_with_a_reason() {
    for row in rows() {
        FOREIGN.iter().for_each(|foreign| refuses(&row, foreign));
    }
}
