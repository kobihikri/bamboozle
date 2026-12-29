#!/bin/sh
# Answers whether the local gate's recorded green is a verdict on THIS tree.
# Exit 0 only when the recorded address equals the tree's own; it never runs the gate.
set -eu
cd "$(dirname "$0")/.."

VERDICT_FILE=".proof-workbench/local-ci-verdict"

if [ ! -f "$VERDICT_FILE" ]; then
  echo "verdict-stands: no gate verdict is recorded — run the local gate"
  exit 1
fi

recorded="$(cat "$VERDICT_FILE")"
standing="$(karma tree-address)"

if [ "$recorded" != "$standing" ]; then
  echo "verdict-stands: the verdict judged $recorded, the tree stands at $standing"
  exit 1
fi
echo "verdict-stands: green at $standing"
