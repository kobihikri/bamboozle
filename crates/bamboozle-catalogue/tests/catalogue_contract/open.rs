//! What is particular to filaments somebody else gathered: clauses CAT-13 to
//! CAT-15, and whose files they are said to be.

use std::time::Duration;

use bamboozle_catalogue::Fetch;
use bamboozle_run::Acquisition;

use crate::rows::open;

const PUBLISHER: &str = "Open Filament Database";

// contract: CAT-13, ACQ-7
#[test]
fn open_data_says_who_gathered_it() {
    let vendor = open::row().catalogue;

    let whose = Fetch::within(Duration::ZERO, u64::MIN).whose(vendor.as_ref());

    assert!(vendor.publisher().contains(PUBLISHER));
    let manufacturers = whose.contains(&format!("belong to {}", vendor.vendor()));
    assert!(whose.contains(PUBLISHER) && !manufacturers, "{whose}");
}

// contract: CAT-14
#[test]
fn open_data_is_refused_where_studio_ships_no_generic_preset() {
    let row = open::row();
    let (offer, last) = (row.offers.first(), row.printer.nozzles.last());
    let wanted = offer.zip(last.map(String::as_str));

    let made = wanted.map(|wanted| row.catalogue.preset(&row.package, wanted));

    let why = made.and_then(Result::err).map(|refused| refused.reason);
    let named = offer.is_some_and(|offer| {
        let why = why.unwrap_or_default();
        why.contains(&offer.material)
    });
    assert!(named, "refused, naming the filament");
}

// contract: CAT-15
#[test]
fn open_data_states_its_vendor_as_the_maker() {
    let row = open::row();
    let maker = format!(r#""filament_vendor":["{}"]"#, row.catalogue.vendor());
    for offer in &row.offers {
        let nozzle = offer.nozzles.first().cloned().unwrap_or_default();
        let made = row.catalogue.preset(&row.package, (offer, &nozzle));
        let body = made.map(|(preset, _)| preset.body).unwrap_or_default();
        let close: String = body.split_whitespace().collect();
        assert!(close.contains(&maker), "{close}");
    }
}
