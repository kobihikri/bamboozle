#!/bin/sh
# The README's films of managing filaments, from end to end: adding them,
# choosing nozzle sizes and removing them. Each has an animation small enough
# to load inline, a still poster, the audit of the run it shows, and its place
# in the README. Every run shown did all it planned; the film of the nozzle
# sizes installs more than one; and no film, these or the others, was taken
# before a filament opened into its nozzle sizes.
set -eu
cd "$(dirname "$0")/.."
SIZES_STAND=1798812000
fail() { echo "films: $1" >&2; exit 1; }
within() { # <file> <most bytes> <fewest bytes>
  [ -f "$1" ] || fail "$1 is missing"
  size=$(wc -c < "$1")
  [ "$size" -le "$2" ] || fail "$1 is $size bytes, over $2"
  [ "$size" -gt "$3" ] || fail "$1 is $size bytes, too small to be one"
}
for film in demo-filament-import demo-nozzle-sizes demo-remove-filaments; do
  within "assets/$film.webp" 3145728 50000
  within "assets/$film-poster.png" 307200 10000
  grep -q "assets/$film.webp" README.md || fail "the README does not show $film"
done
for film in demo-filament-import demo-nozzle-sizes demo-remove-filaments \
  demo-esun-import demo-bring-a-file demo-dry-run; do
  jq -e -s --argjson since "$SIZES_STAND" '
    ([.[] | select(.operation == "apply")] | length > 0 and all(.[]; .outcome == "answered"))
    and all(.[]; (.time | tonumber) > $since)
  ' "docs/demo/$film.audit.jsonl" > /dev/null ||
    fail "$film shows an older screen, or a run that did not do all it planned"
done
sizes=$(grep -o '0\.[0-9] nozzle' docs/demo/demo-nozzle-sizes.audit.jsonl | sort -u | wc -l)
[ "$sizes" -gt 1 ] || fail "the film of the nozzle sizes installs one size"
echo "films: every film shows the present screen, and the three of managing filaments stand in the README"
