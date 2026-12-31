//! The carried row of the source suite: the copy that comes with the program
//! answers what the site before it does not.

use bamboozle_catalogue::{CarriedCatalogue, SiteCatalogue};
use bamboozle_preset::{offers, CatalogueSource};

use super::{serving, FOUND, INDEX, MISSING, PRESET, PRESET_PATH};

/// The copy the program carries, and a printer it has profiles for.
const CARRIED: &[u8] = include_bytes!("../../../../data/polymaker/presets.zip");
const PRINTER: &str = "Bambu Lab H2C 0.4 nozzle";
/// The licence the vendor publishes the files under, carried with them.
const LICENCE: &str = "LICENSE";
const GRANTS: &str = "MIT License";

// contract: SRC-9
#[test]
fn a_carried_copy_answers_every_preset_its_list_names() {
    let carried = CarriedCatalogue::of(CARRIED);

    let index = carried.index().unwrap_or_default();
    let listed = offers(&index, &[PRINTER.to_string()]);
    let paths = listed.iter().map(|offer| offer.path.as_str());
    let missing = paths.filter(|path| carried.preset(path).is_err());
    let missing: Vec<&str> = missing.collect();
    let licence = carried.preset(LICENCE).unwrap_or_default();

    assert!(!listed.is_empty(), "the list names filaments");
    assert!(missing.is_empty(), "and each is carried: {missing:?}");
    assert!(String::from_utf8_lossy(&licence).contains(GRANTS));
}

// contract: SRC-9
#[test]
fn a_carried_copy_answers_only_what_the_site_does_not() {
    let answers = [(FOUND, INDEX), (FOUND, PRESET), (MISSING, MISSING)];
    let (base, _seen) = serving(&answers);
    let site = Box::new(SiteCatalogue::at(&base));
    let source = CarriedCatalogue::of(CARRIED).behind(site);

    let read = [source.index(), source.preset(PRESET_PATH)];
    let refused = source.preset(PRESET_PATH);

    let served = [INDEX, PRESET].map(|text| Ok(text.as_bytes().to_vec()));
    assert_eq!(read, served, "the site is asked first");
    let said = refused.map_err(|refusal| refusal.to_string());
    let sites = said.as_ref().is_err_and(|said| said.contains("404"));
    assert!(
        sites,
        "what neither has is refused as the site did: {said:?}"
    );
}

// contract: SRC-9
#[test]
fn a_carried_copy_answers_when_the_site_is_down() {
    let (base, seen) = serving(&[]);
    let down = seen.join().is_ok();
    let site = Box::new(SiteCatalogue::at(&base));

    let behind = CarriedCatalogue::of(CARRIED).behind(site);

    let alone = CarriedCatalogue::of(CARRIED);
    let read = [behind.index(), behind.preset(LICENCE)];
    assert_eq!(read, [alone.index(), alone.preset(LICENCE)]);
    assert!(down && read.iter().all(Result::is_ok), "both are answered");
    let foreign = CarriedCatalogue::of(PRESET.as_bytes());
    assert!(foreign.index().is_err(), "what is no archive holds nothing");
}
