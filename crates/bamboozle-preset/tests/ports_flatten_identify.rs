//! Flattening and identifying compose: a preset and its chain become the one
//! preset the identity stage returns, flattened against the chain given.

use bamboozle_preset::ports::{standalone, Flattener, Identity};
use bamboozle_preset::{Preset, ID_KEY};

const CHILD_NAME: &str = "Vendor PETG @BBL X1C";
const PARENT_NAME: &str = "Generic PETG @base";
/// The key the stub flattener writes the chain's names under.
const MERGED_FROM_KEY: &str = "merged_from";
/// The key and value the stub identity writes.
const ID_VALUE: &str = "P1234567";

/// A flattener that records the chain it was handed, and an identity that
/// stamps an id onto what it was handed.
struct Stub;

impl Flattener for Stub {
    fn flatten(&self, preset: &Preset, chain: &[Preset]) -> Preset {
        let names = chain.iter().map(|parent| parent.name().to_string());
        preset.clone().with(MERGED_FROM_KEY, names.collect())
    }
}

impl Identity for Stub {
    fn identify(&self, flat: &Preset) -> Vec<Preset> {
        vec![flat.clone().with(ID_KEY, vec![ID_VALUE.to_string()])]
    }
}

fn pair() -> (Preset, Vec<Preset>) {
    (Preset::named(CHILD_NAME), vec![Preset::named(PARENT_NAME)])
}

fn identified() -> Preset {
    let presets = standalone(&Stub, &Stub, &pair());
    let first = presets.into_iter().next();
    first.unwrap_or_else(|| Preset::named(CHILD_NAME))
}

#[test]
fn ports_flatten_identify_answers_the_identified_preset() {
    let preset = identified();

    assert_eq!(
        preset.value(ID_KEY),
        Some([ID_VALUE.to_string()].as_slice()),
        "the answer is what the identity stage returned"
    );
}

#[test]
fn ports_flatten_identify_flattens_against_the_chain_given() {
    let preset = identified();

    assert_eq!(
        preset.value(MERGED_FROM_KEY),
        Some([PARENT_NAME.to_string()].as_slice()),
        "the flattener is handed the chain the pair carries"
    );
}
