//! A flattened preset becomes one standalone preset per compatible printer:
//! named for the filament and the printer, tied to no parent and no cloud
//! record, and all of them carrying the filament's one id.

use bamboozle_preset::{
    filament_id, standalone_presets, Preset, BASE_ID_KEY, FROM_KEY, ID_KEY, INCLUDE_KEY,
    INHERITS_KEY, NAME_KEY, PRINTERS_KEY, SETTINGS_ID_KEY, SETTING_ID_KEY, USER_ORIGIN,
};

const FILAMENT: &str = "Maker PETG";
const VENDOR_NAME: &str = "Maker PETG @BBL X1C";
const PRINTERS: [&str; 2] = ["Bambu Lab X1 Carbon 0.4 nozzle", "Bambu Lab P1S 0.4 nozzle"];
const FIRST_STANDALONE: &str = "Maker PETG @Bambu Lab X1 Carbon 0.4 nozzle";
const VENDOR_PARENT: &str = "Maker PETG base";
const CLOUD_SETTING: &str = "GFSG99_02";
const CLOUD_BASE: &str = "GFSG99";
const TEMPLATE: &str = "filament_template";
const KEPT_KEY: &str = "maker_note";
const KEPT_VALUE: &str = "dry before use";

fn listed(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn tied() -> Preset {
    let named = Preset::named(VENDOR_NAME).with_text(NAME_KEY, VENDOR_NAME);
    let parented = named.with_text(INHERITS_KEY, VENDOR_PARENT);
    let clouded = parented.with_text(SETTING_ID_KEY, CLOUD_SETTING);
    let based = clouded.with_text(BASE_ID_KEY, CLOUD_BASE);
    based.with(INCLUDE_KEY, listed(&[TEMPLATE]))
}

fn flat() -> Preset {
    let stated = tied().with(SETTINGS_ID_KEY, listed(&[VENDOR_NAME]));
    let noted = stated.with(KEPT_KEY, listed(&[KEPT_VALUE]));
    noted.with(PRINTERS_KEY, listed(&PRINTERS))
}

fn first_standalone() -> Preset {
    let presets = standalone_presets(&flat(), None, &[]);
    let first = presets.first().cloned();
    first.unwrap_or_else(|| Preset::named(FILAMENT))
}

// contract: PRE-19
#[test]
fn identity_shape_is_standalone() {
    let preset = first_standalone();

    assert!(renamed(&preset), "named for its printer: {preset:?}");
    assert!(
        untied(&preset),
        "no parent, cloud tie or template: {preset:?}"
    );
    assert!(carried(&preset), "the user's own, values kept: {preset:?}");
}

fn renamed(preset: &Preset) -> bool {
    let own = listed(&[FIRST_STANDALONE]);
    let stated = preset.text(NAME_KEY) == Some(FIRST_STANDALONE);
    let settled = preset.value(SETTINGS_ID_KEY) == Some(own.as_slice());
    preset.name() == FIRST_STANDALONE && stated && settled
}

fn untied(preset: &Preset) -> bool {
    let ties = [SETTING_ID_KEY, BASE_ID_KEY, INCLUDE_KEY];
    let cut = ties.into_iter().all(|key| preset.value(key).is_none());
    cut && preset.text(INHERITS_KEY) == Some("")
}

fn carried(preset: &Preset) -> bool {
    let kept = listed(&[KEPT_VALUE]);
    let valued = preset.value(KEPT_KEY) == Some(kept.as_slice());
    valued && preset.text(FROM_KEY) == Some(USER_ORIGIN)
}

// contract: PRE-20
#[test]
fn identity_shape_shares_one_id() {
    let presets = standalone_presets(&flat(), None, &[]);

    assert_eq!(
        presets.len(),
        PRINTERS.len(),
        "one preset per compatible printer"
    );
    let shared = filament_id(FILAMENT, None, &[]);
    let strays = presets
        .iter()
        .filter(|preset| preset.text(ID_KEY) != Some(shared.as_str()));
    assert_eq!(
        strays.count(),
        usize::MIN,
        "every preset carries the filament's id"
    );
}
