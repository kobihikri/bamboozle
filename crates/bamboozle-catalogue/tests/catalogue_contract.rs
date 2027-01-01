//! The vendor contract suite: `docs/contracts/catalogue.md`, held against
//! every vendor's strategy, each given a package shaped like its own.

use bamboozle_preset::{json_text, preset_from_json, NAME_KEY, PRINTERS_KEY};
use bamboozle_run::{Offer, Package, Printer};

#[path = "catalogue_contract/absent.rs"]
mod absent;
#[path = "catalogue_contract/families.rs"]
mod families;
#[path = "catalogue_contract/open.rs"]
mod open;
mod rows;
#[path = "catalogue_contract/sizes.rs"]
mod sizes;
use rows::{rows, Row};

/// A printer no vendor serves, and packages no vendor publishes.
const STRANGER: &str = "Nobody's Printer";
const FOREIGN: [&str; 4] = [
    "",
    "PK\u{3}\u{4} a bundle",
    r#"{"filaments":[]}"#,
    "PK\u{5}\u{6}\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
];
/// The word a vendor's files of another kind carry.
const ANOTHER_KIND: &str = "Process";
/// What stands before the printer in a preset's name.
const FOR: char = '@';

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
    rows().iter().for_each(named);
}

/// Holds a row to its vendor's name, a host of its files and a licence
/// that is named and placed.
fn named(row: &Row) {
    let (vendor, host) = row.named;
    let licence = row.catalogue.licence();
    assert_eq!(row.catalogue.vendor(), vendor);
    assert!(row.catalogue.hosts().contains(&host.to_string()), "{host}");
    assert!(!licence.name.is_empty(), "the licence of {vendor} is named");
    assert!(!licence.stated_at.is_empty(), "and where: {licence:?}");
}

// contract: CAT-3, CAT-6, CAT-7
#[test]
fn offers_are_one_per_filament_for_the_printers_set_up() {
    rows().iter().for_each(offered);
}

/// Holds a row to its offers for the printer set up, and to none for a
/// printer its vendor does not serve.
fn offered(row: &Row) {
    let served = row.catalogue.offers(&row.package, &set_up(row, true));
    let strange = row.catalogue.offers(&row.package, &set_up(row, false));
    let (read, _) = row.read;
    assert_eq!(served, Ok((row.offers.clone(), read)));
    assert_eq!(strange, Ok((Vec::new(), read)));
}

// contract: CAT-1, CAT-2, CAT-3, CAT-4, CAT-5, CAT-7
#[test]
fn esun_holds_every_clause_polymaker_holds() {
    let all = rows();
    let second = all.iter().skip(usize::from(true)).last();
    let row = second.unwrap_or_else(|| panic!("no second row"));
    named(row);
    offered(row);
    assert!(!row.offers.is_empty(), "the row offers something");
    row.offers.iter().for_each(|offer| holds(row, offer));
    FOREIGN.iter().for_each(|foreign| refuses(row, foreign));
}

// contract: CAT-6
#[test]
fn files_of_another_kind_in_the_package_are_passed_over() {
    for row in rows() {
        let made = row.catalogue.offers(&row.package, &set_up(&row, true));
        let (offers, _) = made.unwrap_or_default();
        let another = |offer: &Offer| offer.material.contains(ANOTHER_KIND);
        assert!(!offers.iter().any(another), "only filaments: {offers:?}");
        assert_eq!(offers.len(), row.offers.len(), "and every filament");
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

// contract: CAT-12
#[test]
fn a_preset_is_named_before_it_is_had() {
    for row in rows() {
        for offer in &row.offers {
            let nozzle = offer.nozzles.last().cloned().unwrap_or_default();
            let name = row.catalogue.named((offer, &nozzle));
            assert_eq!(name, promised(&row, offer, &nozzle));
        }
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

/// Holds that an offer's preset lists the printer asked, at the size asked.
fn fits(row: &Row, offer: &Offer) {
    let nozzle = offer.nozzles.last().cloned().unwrap_or_default();
    let made = row.catalogue.preset(&row.package, (offer, &nozzle)).ok();
    let file = made.and_then(|(preset, _)| preset_from_json(preset.body.as_bytes()).ok());
    let listed = file.and_then(|file| file.value(PRINTERS_KEY).map(|listed| listed.to_vec()));
    let promised = promised(row, offer, &nozzle);
    let (_, asked) = promised.rsplit_once(FOR).unwrap_or_default();
    let listed = listed.unwrap_or_default();
    assert!(listed.iter().any(|listed| listed == asked), "{listed:?}");
}

// contract: CAT-8
#[test]
fn a_preset_lists_the_printer_it_was_asked_for() {
    for row in rows() {
        row.offers.iter().for_each(|offer| fits(&row, offer));
    }
}
