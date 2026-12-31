#!/bin/sh
# The local gate: everything provable on this machine, proven here.
# Exit 0 is the only green; each stage names itself before it runs.
set -eu
cd "$(dirname "$0")/.."

# The guardrails of .claude/rules/contract-first-tests.md. The build runs them
# too, through crates/bamboozle-guard; here they name themselves.
echo "local-ci: facades"
sh scripts/check-facades.sh
echo "local-ci: contracts"
sh scripts/check-contracts.sh --tests
sh scripts/check-quality.sh
echo "local-ci: strategies"
sh scripts/check-strategies.sh
echo "local-ci: fmt"
cargo fmt --all -- --check
echo "local-ci: clippy"
cargo clippy --workspace --all-targets --quiet -- -D warnings
echo "local-ci: test"
cargo test --workspace --quiet
echo "local-ci: build guard"
sh scripts/check-build-guard.sh test
sh scripts/check-build-guard.sh export
echo "local-ci: coverage"
sh scripts/check-coverage.sh

# A green run records the address of the tree it judged; any later edit voids it.
VERDICT_FILE=".proof-workbench/local-ci-verdict"
mkdir -p "$(dirname "$VERDICT_FILE")"
karma tree-address > "$VERDICT_FILE"
echo "local-ci: green at $(cat "$VERDICT_FILE")"
