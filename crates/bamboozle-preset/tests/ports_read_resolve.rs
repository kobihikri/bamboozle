//! Reading and resolving compose: every preset a bundle yields is answered
//! beside the chain the library resolves for it.

use bamboozle_preset::ports::{resolved, BundleReader, ProfileLibrary};
use bamboozle_preset::{Preset, Refusal};

const CHILD_NAME: &str = "Vendor PLA @BBL H2C 0.4 nozzle";
const PARENT_NAME: &str = "Stub parent @BBL H2C";
/// Bundle bytes a stub reader never looks at.
const ANY_BYTES: &[u8] = &[];

/// A reader yielding a fixed list of presets, and a library answering one
/// parent for any of them.
struct Stub {
    yields: Vec<Preset>,
}

impl BundleReader for Stub {
    fn read(&self, _bundle: &[u8]) -> Result<Vec<Preset>, Refusal> {
        Ok(self.yields.clone())
    }
}

impl ProfileLibrary for Stub {
    fn chain(&self, _preset: &Preset) -> Result<Vec<Preset>, Refusal> {
        Ok(vec![Preset::named(PARENT_NAME)])
    }
}

#[test]
fn ports_read_resolve_pairs_each_preset_with_its_chain() {
    let stub = Stub {
        yields: vec![Preset::named(CHILD_NAME)],
    };

    let pairs = resolved(&stub, &stub, ANY_BYTES);

    let expected = vec![(Preset::named(CHILD_NAME), vec![Preset::named(PARENT_NAME)])];
    assert_eq!(pairs, Ok(expected), "each preset stands beside its chain");
}

#[test]
fn ports_read_resolve_answers_nothing_for_an_empty_bundle() {
    let stub = Stub { yields: Vec::new() };

    let pairs = resolved(&stub, &stub, ANY_BYTES);

    assert!(
        pairs.is_ok_and(|pairs| pairs.is_empty()),
        "a bundle yielding no preset resolves no chain"
    );
}
