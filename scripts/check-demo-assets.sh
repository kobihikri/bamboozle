#!/bin/sh
# The README's film for the filament-import use case: an animation small
# enough to load inline and a still poster. Fails on a missing file, a wrong
# format, or a file past its budget.
set -eu
cd "$(dirname "$0")/.."
fail() { echo "demo-assets: $1" >&2; exit 1; }
within() {
  [ -f "$1" ] || fail "$1 is missing"
  size=$(wc -c < "$1")
  [ "$size" -le "$2" ] || fail "$1 is $size bytes, over $2"
  [ "$size" -gt "$3" ] || fail "$1 is $size bytes, too small to be a film"
}
ANIMATION=assets/demo-filament-import.webp
POSTER=assets/demo-filament-import-poster.png
within "$ANIMATION" 4194304 200000
within "$POSTER" 204800 10000
head -c 12 "$ANIMATION" | LC_ALL=C grep -aq 'WEBP' || fail "$ANIMATION is not a WebP file"
head -c 4 "$POSTER" | LC_ALL=C grep -aq 'PNG' || fail "$POSTER is not a PNG file"
[ ! -e assets/demo-fast.gif ] || fail "the superseded clip assets/demo-fast.gif is still here"
echo "demo-assets: animation and poster present and within budget"
