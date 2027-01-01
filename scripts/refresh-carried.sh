#!/bin/sh
# Refreshes the copies the program carries for when a site is down. Of
# Polymaker: their list, every profile it names for Bambu Studio and their
# licence, from the repository they publish them in. Of eSUN: the package of its
# filaments the Open Filament Database publishes.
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

OPEN=OpenFilamentCollective/open-filament-database
curl -fsSL --max-time 60 -o "$work/LICENSE" "https://raw.githubusercontent.com/$OPEN/main/LICENSE"
grep -q '^Permission is hereby granted, free of charge' "$work/LICENSE" || { echo "refresh-carried: the licence of the open data is no longer MIT; eSUN's copy was left as it was"; exit 1; }
curl -fsSL --max-time 60 -o "$work/esun_3d.zip" https://api.openfilamentdatabase.org/orcaslicer/bundles/esun_3d.zip
unzip -tq "$work/esun_3d.zip"
mkdir -p data/esun
mv "$work/esun_3d.zip" data/esun/esun_3d.zip
printf '%s\n' "$(date +%s)" > data/esun/retrieved.txt
echo "refresh-carried: $(unzip -Z1 data/esun/esun_3d.zip | grep -c '(OFD).json$') eSUN filaments, $(wc -c < data/esun/esun_3d.zip) bytes"
rm -rf "$work"
