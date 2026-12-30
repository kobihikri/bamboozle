//! The writer of a dry run: it answers as a writer that succeeded would, and
//! writes nothing.

use bamboozle_run::{Answer, Change, Files, Plan, PresetWriter, Studio};

const NOTHING: u64 = 0;

/// The preset writer composed under `--dry-run`.
pub struct DryWriter;

impl PresetWriter for DryWriter {
    fn apply(&self, _studio: &Studio, _change: &Change) -> Answer<Files> {
        Ok((Files::default(), NOTHING))
    }
    fn verify(&self, _studio: &Studio, plan: &Plan) -> Answer<Vec<bool>> {
        Ok((vec![true; plan.changes.len()], NOTHING))
    }
}
