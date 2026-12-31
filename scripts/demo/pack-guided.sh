#!/bin/sh
# Packs one film cut by cut-guided.sh into the README's assets, on the
# machine that holds this repository:
#   sh scripts/demo/pack-guided.sh <folder of cuts> <take> <film name>
# The folder holds <film>.frames/ and <film>.png from cut-guided.sh, and
# <take>.audit.jsonl from take-guided.sh.
set -eu
CUTS=$1
TAKE=$2
FILM=$3
cd "$(dirname "$0")/../.."
MILLISECONDS_A_FRAME=200
img2webp -loop 0 -min_size -lossy -q 70 -m 6 -d "$MILLISECONDS_A_FRAME" \
  "$CUTS/$FILM.frames"/*.png -o "assets/$FILM.webp"
/usr/bin/install -m 644 "$CUTS/$FILM.png" "assets/$FILM-poster.png"
/usr/bin/install -m 644 "$CUTS/$TAKE.audit.jsonl" "docs/demo/$FILM.audit.jsonl"
