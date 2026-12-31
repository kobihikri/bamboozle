#!/bin/sh
# Refreshes the copy of Polymaker's Bambu Studio profiles that the program
# carries for when their site is down: their list, every profile it names for
# Bambu Studio and their licence, from the repository they publish them in.
#   sh scripts/refresh-carried.sh
# The time it was retrieved is written beside it, in seconds since 1970.
set -eu
cd "$(dirname "$0")/.."

FROM=https://github.com/Polymaker3D/Polymaker-Preset
INTO="$PWD/data/polymaker"
work="$(mktemp -d)"

git clone --quiet --depth 1 "$FROM" "$work/published"
grep -q '^MIT License' "$work/published/LICENSE" || { echo "refresh-carried: the licence is no longer MIT; nothing was changed"; exit 1; }
(
  cd "$work/published"
  jq -r '.presets[] | select(.slicer == "BambuStudio") | .path' index.json | sort -u > "$work/paths.txt"
  zip -q -9 -X "$work/presets.zip" index.json LICENSE
  zip -q -9 -X "$work/presets.zip" -@ < "$work/paths.txt"
)
mkdir -p "$INTO"
mv "$work/presets.zip" "$INTO/presets.zip"
printf '%s\n' "$(date +%s)" > "$INTO/retrieved.txt"
echo "refresh-carried: $(grep -c . "$work/paths.txt") profiles of $(git -C "$work/published" log -1 --format=%cs), $(wc -c < "$INTO/presets.zip") bytes"
rm -rf "$work"
