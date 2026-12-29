//! `bambu import filament <bundle>.bbsflmt` — the composition root. It wires
//! the pure preset logic to the Studio writer and owns nothing else.
//!
//! Until the skeleton step lands, the binary refuses every invocation by name
//! rather than pretending to import.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("bambu: not implemented yet — see docs/filament-import-path/ledger.json");
    ExitCode::from(2)
}
