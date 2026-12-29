#!/bin/sh
# The local gate: everything provable on this machine, proven here.
# Exit 0 is the only green; each stage names itself before it runs.
set -eu
cd "$(dirname "$0")/.."

echo "local-ci: fmt"
cargo fmt --all -- --check
echo "local-ci: clippy"
cargo clippy --workspace --all-targets --quiet -- -D warnings
echo "local-ci: test"
cargo test --workspace --quiet

# A green run records the address of the tree it judged; any later edit voids it.
VERDICT_FILE=".proof-workbench/local-ci-verdict"
mkdir -p "$(dirname "$VERDICT_FILE")"
karma tree-address > "$VERDICT_FILE"
echo "local-ci: green at $(cat "$VERDICT_FILE")"
