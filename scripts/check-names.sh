#!/bin/sh
# Holds the product's name: no crate, path or line of the living tree still says
# bfi. History is left alone: closed ledgers, traceability and lessons record
# the names things had when they were written.
set -eu
cd "$(dirname "$0")/.."

LIVING='crates Cargo.toml Cargo.lock scripts data/mutations docs/design .claude/harness.json .claude/skills .github README.md install.sh install.ps1'
failed=0

paths="$(git ls-files -co --exclude-standard -- $LIVING | grep -E 'bfi[-_]' || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$paths" ]; then
  echo "check-names: these paths still say bfi:"
  echo "$paths"
  failed=1
fi

lines="$(git grep -nI --untracked -E -e 'bfi[-_]' -- $LIVING ':!scripts/check-names.sh' || :)" # wait-exempt: no-capability an absent match is the green case
if [ -n "$lines" ]; then
  echo "check-names: these lines still say bfi:"
  echo "$lines" | cut -c1-160
  failed=1
fi

[ "$failed" -eq 0 ] && echo "check-names: green"
exit "$failed"
