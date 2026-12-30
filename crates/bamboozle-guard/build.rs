//! Fails the build when a guardrail of the repository is broken: a test on
//! no contract clause, a facade naming no contract, an export nobody declared,
//! a quality limit broken by something new, a strategy built outside the
//! composition site or measuring for itself.
//! The guardrails are the shell checks the local gate also runs.

use std::path::Path;
use std::process::{Command, ExitCode};

/// How many folders lie between this crate and the repository's root.
const DEPTH: usize = 2;
const REPOSITORY: &str = ".git";
const SHELL: &str = "sh";
const WATCHED: [&str; 6] = [
    ".claude/quality-baseline.json",
    "crates",
    "docs/contracts",
    "docs/bamboozle-guided-path",
    "scripts",
    ".claude/harness.json",
];
const GUARDRAILS: [&str; 4] = [
    "scripts/check-facades.sh",
    "scripts/check-contracts.sh --tests",
    "scripts/check-quality.sh",
    "scripts/check-strategies.sh",
];

fn main() -> ExitCode {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    match here.ancestors().nth(DEPTH) {
        Some(root) if guarded(root) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

/// Whether every guardrail holds for the repository at `root`.
fn guarded(root: &Path) -> bool {
    for watched in WATCHED {
        println!("cargo:rerun-if-changed={}", root.join(watched).display());
    }
    if !root.join(REPOSITORY).exists() {
        println!("cargo:warning=no repository here, so the guardrails were not run");
        return true;
    }
    GUARDRAILS.iter().all(|guardrail| held(root, guardrail))
}

/// Runs one guardrail, a script and the words it takes, from the repository's
/// root and says what it refused.
fn held(root: &Path, guardrail: &str) -> bool {
    let ran = Command::new(SHELL)
        .args(guardrail.split_whitespace())
        .current_dir(root)
        .output();
    let refused = match &ran {
        Ok(output) if output.status.success() => return true,
        Ok(output) => String::from_utf8_lossy(&output.stdout).into_owned(),
        Err(failure) => failure.to_string(),
    };
    eprintln!("the guardrail {guardrail} refused this build:\n{refused}");
    false
}
