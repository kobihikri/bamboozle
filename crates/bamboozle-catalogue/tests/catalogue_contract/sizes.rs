//! Every nozzle size of a printer, whoever the vendor is, over the generic
//! presets of a made-up Studio: CAT-16 to CAT-18.

use bamboozle_catalogue::EverySize;
use bamboozle_preset::{preset_from_json, Preset as Stored, INHERITS_KEY, PRINTERS_KEY};
use bamboozle_run::{Catalogue, Offer, Printer};

use crate::rows::open::Shipped;
use crate::rows::{rows, Row};
use crate::{promised, set_up, FOR};

/// A size finer than any vendor here publishes.
const FINE: &str = "0.2";
/// The generic presets of that Studio: for the fine size, and the others.
const FOR_FINE: &str = "Generic PLA @Fine";
const FOR_OTHERS: &str = "Generic PLA @Others";
/// A word that says a filament carries particles.
const FILLED: &str = "silk";
/// A value every adapted preset keeps, and the one a finer size leaves out.
const KEPT_AND_LEFT: &str = "nozzle_temperature filament_max_volumetric_speed";

/// A row's printer with the fine size before its own.
fn printer(row: &Row) -> Printer {
    let fine = vec![FINE.to_string()];
    Printer {
        nozzles: [fine, row.printer.nozzles.clone()].concat(),
        ..row.printer.clone()
    }
}

/// The generic presets for every size of this printer.
fn shipped(printer: &Printer) -> Shipped {
    let at = |size: &String| format!("{} {size} nozzle", printer.name);
    let (fine, others): (Vec<String>, Vec<String>) = printer
        .nozzles
        .iter()
        .map(at)
        .partition(|at| at.contains(FINE));
    Shipped(vec![
        (FOR_FINE.to_string(), fine),
        (FOR_OTHERS.to_string(), others),
    ])
}

/// Every row with its vendor under the strategy, and what that offers.
fn widened() -> Vec<(Row, Vec<Offer>)> {
    let wide = |row: Row| {
        let printer = printer(&row);
        let vendor = EverySize::of(row.catalogue, Box::new(shipped(&printer)));
        let made = vendor.offers(&row.package, &[printer]);
        let (offers, _) = made.unwrap_or_default();
        let catalogue = Box::new(vendor);
        (Row { catalogue, ..row }, offers)
    };
    rows().into_iter().map(wide).collect()
}

fn carries(offer: &Offer) -> bool {
    offer.material.contains(FILLED)
}

/// The preset made for an offer at a size: what it inherits, and its file.
fn stored(row: &Row, offer: &Offer, size: &str) -> (String, Stored) {
    let made = row.catalogue.preset(&row.package, (offer, size));
    let (preset, _) = made.unwrap_or_else(|refused| panic!("none at {size}: {refused:?}"));
    let file = preset_from_json(preset.body.as_bytes());
    (preset.inherits, file.unwrap_or_else(|_| Stored::named("")))
}

// contract: CAT-16
#[test]
fn each_size_of_the_printer_is_offered_whoever_the_vendor() {
    for (row, offers) in widened() {
        assert_eq!(offers.len(), row.offers.len());
        for (offer, published) in offers.iter().zip(&row.offers) {
            let sizes = printer(&row).nozzles.into_iter();
            let sizes: Vec<String> = sizes.skip(usize::from(carries(offer))).collect();
            let own = |size: &&String| !published.nozzles.contains(size);
            let adapted: Vec<String> = sizes.iter().filter(own).cloned().collect();
            assert_eq!(offer.material, published.material);
            assert_eq!((&offer.nozzles, &offer.adapted), (&sizes, &adapted));
        }
    }
}

// contract: CAT-16
#[test]
fn a_printer_the_vendor_does_not_serve_is_offered_nothing() {
    for (row, _) in widened() {
        let strange = row.catalogue.offers(&row.package, &set_up(&row, false));
        let (offers, _) = strange.unwrap_or_default();
        assert_eq!(offers, Vec::new());
    }
}

// contract: CAT-18
#[test]
fn a_filled_filament_is_not_offered_at_a_finer_size() {
    let all = widened().into_iter().flat_map(|(_, offers)| offers);
    let filled: Vec<Offer> = all.filter(carries).collect();

    assert!(!filled.is_empty(), "a row holds one");
    let fine = |offer: &Offer| offer.nozzles.iter().any(|size| size == FINE);
    assert!(!filled.iter().any(fine), "{filled:?}");
}

/// Holds one adapted preset to its name, its one printer, its parent and
/// the values of the published one.
fn fitted(row: &Row, offer: &Offer, size: &String) {
    let published = offer.published().last().unwrap_or_default();
    let (_, near) = stored(row, offer, published);
    let (inherits, made) = stored(row, offer, size);
    let name = promised(row, offer, size);
    let at = name.rsplit_once(FOR).map(|(_, at)| vec![at.to_string()]);
    let fine = size == FINE;
    let (heat, flow) = KEPT_AND_LEFT.split_once(' ').unwrap_or_default();
    let limit = near.value(flow).filter(|_| !fine);
    assert_eq!(made.name(), name);
    assert_eq!(made.value(PRINTERS_KEY), at.as_deref());
    assert_eq!(inherits, [FOR_OTHERS, FOR_FINE][usize::from(fine)]);
    assert_eq!(made.text(INHERITS_KEY), Some(inherits.as_str()));
    assert_eq!(made.value(heat), near.value(heat));
    assert_eq!(made.value(flow), limit, "{name}");
}

// contract: CAT-17
#[test]
fn an_adapted_preset_keeps_the_vendors_values_on_the_generic_of_its_size() {
    for (row, offers) in widened() {
        for offer in &offers {
            assert!(!offer.adapted.is_empty(), "{offer:?}");
            offer
                .adapted
                .iter()
                .for_each(|size| fitted(&row, offer, size));
        }
    }
}

// contract: CAT-17
#[test]
fn a_published_size_is_made_as_the_vendor_makes_it() {
    for (own, (row, offers)) in rows().into_iter().zip(widened()) {
        for offer in &offers {
            let size = offer.published().next().unwrap_or_default();
            let [made, vendors] =
                [&row, &own].map(|row| row.catalogue.preset(&row.package, (offer, size)).ok());
            assert!(made.is_some());
            assert_eq!(made, vendors);
        }
    }
}

// contract: CAT-17
#[test]
fn a_size_with_no_generic_preset_is_refused_by_name() {
    for (row, (_, offers)) in rows().into_iter().zip(widened()) {
        let vendor = EverySize::of(row.catalogue, Box::new(Shipped(Vec::new())));
        for offer in &offers {
            let size = offer.adapted.first().cloned().unwrap_or_default();
            let made = vendor.preset(&row.package, (offer, &size));
            let why = made.err().map(|refused| refused.reason).unwrap_or_default();
            assert!(why.contains(&offer.material), "{why:?}");
        }
    }
}
