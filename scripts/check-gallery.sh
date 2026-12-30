#!/bin/sh
# Holds docs/design/screens.md equal to what the screen's code draws today.
#
#   sh scripts/check-gallery.sh           fails when the page and the code differ
#   sh scripts/check-gallery.sh --write   writes the page afresh from the code
set -eu

cd "$(dirname "$0")/.."
page=docs/design/screens.md
fresh=target/gallery/screens.md

mkdir -p target/gallery
cargo run --quiet -p bamboozle-tui --example gallery -- page > "$fresh"

if [ "${1:-}" = "--write" ]; then
    cp "$fresh" "$page"
    echo "check-gallery: wrote $page"
    exit 0
fi

if cmp -s "$fresh" "$page"; then
    echo "check-gallery: green, $(grep -c '^### ' "$page") screens"
    exit 0
fi

echo "check-gallery: $page is not what the code draws; run: sh scripts/check-gallery.sh --write" >&2
exit 1
