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
sh -n scripts/demo/lib.sh || fail "lib.sh does not parse"
grep -q 'x11grab' scripts/demo/lib.sh || fail "lib.sh records nothing"
for take in take-fast.sh take-tedious.sh; do
  grep -q 'lib\.sh' "scripts/demo/$take" || fail "$take does not use the recorder"
  grep -q '^begin ' "scripts/demo/$take" || fail "$take never starts recording"
  grep -q '^finish$' "scripts/demo/$take" || fail "$take never ends its recording"
done
echo "demo-scripts: stage and both takes are scripted, every shot present"
