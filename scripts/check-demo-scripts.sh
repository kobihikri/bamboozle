#!/bin/sh
# The demo film is recorded by scripts, one per side, from one staged state.
# Fails unless each script exists, parses, and carries every shot the
# screenplay names for it.
set -eu
cd "$(dirname "$0")/.."
fail() { echo "demo-scripts: $1" >&2; exit 1; }
holds() { grep -q "shot $2\\b" "scripts/demo/$1" || fail "$1 lacks shot $2"; }
for script in stage.sh take-tedious.sh take-fast.sh; do
  [ -f "scripts/demo/$script" ] || fail "$script is missing"
  sh -n "scripts/demo/$script" || fail "$script does not parse"
done
for shot in L1 L2 L3 L4 L5 L6 L7 L8 L9; do holds take-tedious.sh "$shot"; done
for shot in R1 R2 R3; do holds take-fast.sh "$shot"; done
grep -q 'x11grab' scripts/demo/take-fast.sh || fail "take-fast.sh records nothing"
grep -q 'x11grab' scripts/demo/take-tedious.sh || fail "take-tedious.sh records nothing"
echo "demo-scripts: stage and both takes are scripted, every shot present"
