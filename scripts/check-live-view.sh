#!/bin/sh
# The live view shows what a person would really have: Polymaker's own list,
# fetched from its site, and filaments of it that install. It contacts
# presets.polymaker.com and writes to the throwaway folder of the live view
# alone.
set -eu
cd "$(dirname "$0")/.."

FILAMENTS="Fiberon ASA-CF08,PolyTerra PLA"
WANTED=2
said=target/live-view.txt

fail() { echo "check-live-view: $1" >&2; exit 1; }

[ -f scripts/lay-live-view.sh ] || fail "nothing lays the live view's folder"
play="$(mktemp -d)/live"
trap 'rm -rf "$(dirname "$play")"' EXIT
sh scripts/lay-live-view.sh "$play"

cargo build --quiet -p bamboozle-cli
target/debug/bamboozle --plain --studio-dir "$play/studio-folder" --downloads "$play/downloads" \
  --add "${FILAMENTS%,*}" --add "${FILAMENTS#*,}" --nozzle 0.4 --yes > "$said" 2>&1 ||
  { cat "$said"; fail "the run did not end well"; }
written=$(find "$play/studio-folder/user" -name 'Polymaker *.json' | wc -l | tr -d ' ')
[ "$written" = "$WANTED" ] || { cat "$said"; fail "$written of $WANTED filaments were installed"; }
echo "check-live-view: $written filaments of Polymaker's own list installed in the throwaway folder"
