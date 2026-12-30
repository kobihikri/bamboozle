//! A preset carries its settings by key: what was set is read back, and a key
//! nobody set answers nothing.

use bamboozle_preset::Preset;

const PRESET_NAME: &str = "Polymaker HT-PLA Pro @BBL H2C";
const FLOW_KEY: &str = "filament_flow_ratio";
const FLOW_VALUE: &str = "0.98";
const UNSET_KEY: &str = "filament_cost";

fn flow() -> Vec<String> {
    vec![FLOW_VALUE.to_string()]
}

// contract: PRE-40
#[test]
fn preset_value_reads_back_what_was_set() {
    let preset = Preset::named(PRESET_NAME).with(FLOW_KEY, flow());

    assert_eq!(preset.name(), PRESET_NAME, "the preset keeps its name");
    assert_eq!(
        preset.value(FLOW_KEY),
        Some(flow().as_slice()),
        "a setting written onto a preset is read back by its key"
    );
}

// contract: PRE-41
#[test]
fn preset_value_answers_nothing_for_an_unset_key() {
    let preset = Preset::named(PRESET_NAME).with(FLOW_KEY, flow());

    assert_eq!(
        preset.value(UNSET_KEY),
        None,
        "an unset key answers nothing"
    );
}
